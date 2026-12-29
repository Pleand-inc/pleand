use std::time::{Duration, SystemTime};

use pleand_engine::{Act, Value};
use pleand_state::OnDrift;

use crate::migrations::Migrations;
use crate::service::{in_short, text};
use crate::setting::{sending, waiting, Fate, Setting};

const NUMBER_OF_THE_PRODUCT: &str =
    "select assigned ->> 'number' from pleand.things where address = 'shop.shirt'";

fn shirt_for(price: i64) -> String {
    format!("shop.shirt cafe24::Product {{ code: \"SHIRT\", price: {price} }}")
}

fn made(price: i64) -> Migrations {
    Migrations::default().then("first", &[&shirt_for(price)])
}

fn prices(setting: &Setting) -> Vec<Value> {
    let products = setting.service.fields_of_each("Product");
    products
        .iter()
        .map(|fields| fields["price"].clone())
        .collect()
}

#[test]
fn a_making_whose_answer_is_lost() {
    for (name, fate, makings) in [
        ("answer_lost", Fate::WithoutAnAnswer, 1),
        ("request_lost", Fate::LostOnItsWay, 1),
    ] {
        let mut setting = Setting::new(name);
        let is_made_again = matches!(fate, Fate::LostOnItsWay);
        setting.stopped_at(&made(1), ("create shop.shirt", fate));
        assert_eq!(
            setting.service.received().len(),
            usize::from(!is_made_again)
        );

        setting.carry_out(&made(1)).unwrap();

        assert_eq!(setting.service.looks(), 1);
        assert_eq!(setting.service.received().len(), makings);
        assert_eq!(prices(&setting), [Value::Int(1)]);
        assert_eq!(setting.database.one(NUMBER_OF_THE_PRODUCT), "28");
    }
}

#[test]
fn a_look_long_after_the_request() {
    const HOUR: Duration = Duration::from_hours(1);
    let mut setting = Setting::new("look_after_an_hour");
    let begun = SystemTime::now();
    setting.stopped_at(&made(1), ("create shop.shirt", Fate::WithoutAnAnswer));
    let stopped = SystemTime::now();
    setting.database.let_time_pass(HOUR);

    let Act::Look(looking) = setting.begun(&made(1)).next().unwrap() else {
        panic!("the run does not look");
    };

    let around = Duration::from_mins(1);
    assert!(looking.since() + HOUR + around > begun);
    assert!(looking.since() + HOUR < stopped + around);
}

#[test]
fn a_change_and_a_deletion_whose_answer_is_lost() {
    let changed = made(1).then("price", &[&shirt_for(2)]);
    let deleted = changed.then("deleted", &[]);
    for (name, requests) in [("arrived", 1), ("did_not_arrive", 2)] {
        let mut setting = Setting::new(&format!("change_{name}"));
        setting.carry_out(&made(1)).unwrap();

        for (migrations, request) in [
            (&changed, "update shop.shirt"),
            (&deleted, "delete shop.shirt"),
        ] {
            setting.service.forget_what_was_received();
            let mut sent = Vec::new();
            let lost = setting.carry_out_with(migrations, |request| {
                sent.push(in_short(request));
                if requests == 1 {
                    Fate::WithoutAnAnswer
                } else {
                    Fate::LostOnItsWay
                }
            });
            assert!(lost.is_err());
            setting
                .carry_out_with(migrations, |request| {
                    sent.push(in_short(request));
                    Fate::Answered
                })
                .unwrap();

            assert_eq!(sent, vec![request; requests]);
        }

        assert_eq!(prices(&setting), [], "{name}");
        assert_eq!(
            setting.kept(),
            [
                "shop.shirt price 1 of the tool 0002_price",
                "shop.shirt {\"code\": \"SHIRT\", \"price\": 2} of the tool 0003_deleted",
            ],
            "{name}"
        );
    }
}

#[test]
fn a_request_that_arrives_late() {
    let mut setting = Setting::new("late");
    let first = sending(setting.begun(&made(1)));
    let request = first.request_within_its_time().unwrap().clone();
    let ended = first.answered(pleand_engine::Answer::NotKnown).next();
    assert!(ended.is_err());

    let records = setting.read(&made(1)).unwrap();
    assert_eq!(records.time_to_wait(setting.limits), None);
    let waiting = waiting(records.begin(setting.limits).unwrap());
    setting.service.carry_out(&request);
    setting.database.let_time_pass(waiting.time());
    setting
        .go_on(waiting.is_over(), |_| Fate::Answered)
        .unwrap();

    assert_eq!(setting.service.received_in_short(), ["create shop.shirt"]);
    assert_eq!(setting.database.one(NUMBER_OF_THE_PRODUCT), "28");
}

#[test]
fn a_value_that_a_person_set_after_the_request() {
    let changed = made(1).then("price", &[&shirt_for(2)]);
    let mut setting = Setting::with("after_the_request", OnDrift::Revert);
    setting.carry_out(&changed).unwrap();
    setting
        .service
        .is_changed_by_a_person(28, ("price", Value::Int(3)));
    setting.stopped_at(&changed, ("update shop.shirt", Fate::WithoutAnAnswer));
    setting
        .service
        .is_changed_by_a_person(28, ("price", Value::Int(4)));

    setting.carry_out(&changed).unwrap();

    assert_eq!(prices(&setting), [Value::Int(2)]);
    assert_eq!(
        setting.kept(),
        [
            "shop.shirt price 3 of a person 0002_price",
            "shop.shirt price 4 of a person 0002_price"
        ]
    );
}

#[test]
fn a_later_migration_that_takes_the_change_back() {
    let changed = made(1).then("price", &[&shirt_for(2)]);
    let back = changed.then("back", &[&shirt_for(1)]);
    for (name, fate, requests) in [
        ("arrived", Fate::WithoutAnAnswer, vec![Value::Int(1)]),
        ("did_not_arrive", Fate::LostOnItsWay, Vec::new()),
    ] {
        let mut setting = Setting::new(&format!("taken_back_{name}"));
        setting.carry_out(&made(1)).unwrap();
        setting.stopped_at(&changed, ("update shop.shirt", fate));
        setting.service.forget_what_was_received();

        setting.carry_out(&back).unwrap();

        assert_eq!(setting.service.changes_of("price"), requests);
        assert_eq!(prices(&setting), [Value::Int(1)]);
    }
}

fn named(name: &str, price: i64) -> String {
    format!("shop.shirt cafe24::Product {{ name: \"{name}\", price: {price} }}")
}

fn stopped_with_two_fields(name: &str, on_drift: OnDrift) -> (Setting, Migrations) {
    let first = Migrations::default().then("first", &[&named("old", 1)]);
    let both = first.then("both", &[&named("new", 2)]);
    let mut setting = Setting::with(name, on_drift);
    setting.carry_out(&first).unwrap();
    setting.stopped_at(&both, ("update shop.shirt", Fate::WithoutAnAnswer));
    setting.service.forget_what_was_received();
    (setting, both)
}

#[test]
fn a_change_of_two_fields_of_which_a_person_changed_one() {
    let of_the_person = ("name", text("by hand"));
    let (mut fails, both) = stopped_with_two_fields("two_fields_fail", OnDrift::Fail);
    fails
        .service
        .is_changed_by_a_person(28, of_the_person.clone());
    assert_eq!(
        fails.message_of_a_run(&both),
        "the service is not as the tool left it:\n  shop.shirt name: the tool wrote \"new\", and the service has \"by hand\""
    );

    let (mut reverts, both) = stopped_with_two_fields("two_fields_revert", OnDrift::Revert);
    reverts.service.is_changed_by_a_person(28, of_the_person);
    reverts.carry_out(&both).unwrap();

    assert_eq!(reverts.service.changes_of("name"), [text("new")]);
    assert_eq!(reverts.service.changes_of("price"), []);
    for setting in [fails, reverts] {
        let kept = setting.kept();
        assert_eq!(
            kept[..2],
            [
                "shop.shirt name \"old\" of the tool 0002_both",
                "shop.shirt price 1 of the tool 0002_both"
            ]
        );
        let of_the_person = "shop.shirt name \"by hand\" of a person 0002_both";
        let is_kept = kept.get(2).is_some_and(|row| row == of_the_person);
        assert_eq!(is_kept, setting.environment.on_drift == OnDrift::Revert);
        assert!(kept.len() <= 3);
    }
}

#[test]
fn a_change_of_which_the_service_has_one_half() {
    let (mut setting, both) = stopped_with_two_fields("one_half", OnDrift::Ignore);
    setting
        .service
        .is_changed_by_a_person(28, ("price", Value::Int(1)));

    setting.carry_out(&both).unwrap();

    assert_eq!(setting.service.changes_of("name"), [text("new")]);
    assert_eq!(setting.service.changes_of("price"), [Value::Int(2)]);
    assert_eq!(
        setting.kept(),
        [
            "shop.shirt name \"old\" of the tool 0002_both",
            "shop.shirt price 1 of the tool 0002_both"
        ]
    );
}

#[test]
fn a_change_of_a_secret() {
    let with = |secret: &str| format!("shop.shirt cafe24::Product {{ key: secret(\"{secret}\") }}");
    let first = Migrations::default().then("first", &[&with("OLD")]);
    let changed = first.then("secret", &[&with("NEW")]);
    let mut setting = Setting::with("secret_lost", OnDrift::Ignore);
    setting.carry_out(&first).unwrap();
    setting.stopped_at(&changed, ("update shop.shirt", Fate::LostOnItsWay));
    assert_eq!(setting.service.changes_of("key"), []);
    setting.service.forget_what_was_received();

    setting.carry_out(&changed).unwrap();

    assert_eq!(
        setting.service.changes_of("key"),
        [Value::Secret("NEW".to_owned())]
    );
    assert_eq!(
        setting.service.acts(),
        ["read shop.shirt 28()", "update shop.shirt"]
    );
}

#[test]
fn an_equal_product_of_a_person() {
    let mut before = Setting::new("person_before");
    let first = sending(before.begun(&made(1)));
    let request = first.request_within_its_time().unwrap().clone();
    drop(first);
    let of_the_person = before.service.has_had_for_long(&request);
    before.service.carry_out(&request);

    before.carry_out(&made(1)).unwrap();

    assert_eq!(of_the_person, 28);
    assert_eq!(before.database.one(NUMBER_OF_THE_PRODUCT), "29");

    let mut after = Setting::new("person_after");
    after.stopped_at(&made(1), ("create shop.shirt", Fate::WithoutAnAnswer));
    after.service.carry_out(&request);

    let stopped = after.carry_out(&made(1));

    assert_eq!(
        stopped.unwrap_err().message(),
        "the service has 2 things that fit `shop.shirt`, whose making got no answer, and the records can take one. Delete those that are not wanted there, and start again"
    );
    assert_eq!(
        after.database.one("select address from pleand.request"),
        "shop.shirt"
    );
}
