use std::time::{Duration, SystemTime};

use pleand_engine::{Act, Value};

use crate::migrations::Migrations;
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
    let mut setting = Setting::new("change_lost");
    setting.carry_out(&made(1)).unwrap();

    for (migrations, request, after) in [
        (changed, "update shop.shirt", vec![Value::Int(2)]),
        (deleted, "delete shop.shirt", Vec::new()),
    ] {
        setting.service.forget_what_was_received();
        setting.stopped_at(&migrations, (request, Fate::WithoutAnAnswer));
        setting.carry_out(&migrations).unwrap();

        let [first, second] = setting.service.received() else {
            panic!("{:?}", setting.service.received());
        };
        assert_eq!(first, second);
        assert_eq!(setting.service.received_in_short(), [request, request]);
        assert_eq!(prices(&setting), after);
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
    assert_eq!(records.time_to_wait(setting.times), None);
    let waiting = waiting(records.begin(setting.times).unwrap());
    setting.service.carry_out(&request);
    setting.database.let_time_pass(waiting.time());
    setting
        .go_on(waiting.is_over(), |_| Fate::Answered)
        .unwrap();

    assert_eq!(setting.service.received_in_short(), ["create shop.shirt"]);
    assert_eq!(setting.database.one(NUMBER_OF_THE_PRODUCT), "28");
}

#[test]
fn a_later_migration_that_takes_the_change_back() {
    let changed = made(1).then("price", &[&shirt_for(2)]);
    let back = changed.then("back", &[&shirt_for(1)]);
    let mut setting = Setting::new("taken_back");
    setting.carry_out(&made(1)).unwrap();
    setting.stopped_at(&changed, ("update shop.shirt", Fate::LostOnItsWay));
    setting.service.forget_what_was_received();

    let mut sent = Vec::new();
    let run = setting.begun(&back);
    setting
        .go_on(run, |request| {
            sent.push(format!("{:?}", request.body));
            Fate::Answered
        })
        .unwrap();

    assert_eq!(setting.service.received_in_short().len(), 2);
    assert!(sent[0].contains("Int(2)"), "{sent:?}");
    assert!(sent[1].contains("Int(1)"), "{sent:?}");
    assert_eq!(prices(&setting), [Value::Int(1)]);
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
