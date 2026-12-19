use std::num::NonZeroUsize;

use pleand_engine::{AnswerOfAReading, Found, Run, ThingOfTheService};
use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::setting::{message_of_the_end, reading, Fate, Setting};

const THERE: &str = "select address || ' ' || (there -> 0 ->> 'value') from pleand.request";

fn at_the_price(price: i64) -> [String; 3] {
    ["a", "b", "c"].map(|name| product(name, &format!("price: {price}")))
}

fn first() -> Migrations {
    Migrations::default().then("first", &at_the_price(1).each_ref().map(String::as_str))
}

fn second() -> Migrations {
    first().then("second", &at_the_price(2).each_ref().map(String::as_str))
}

fn message_after(run: Run, answer: AnswerOfAReading) -> String {
    message_of_the_end(reading(run).answered(answer))
}

fn not_read(why: &str) -> String {
    format!("the things of the type `Product` in `shop` could not be read: {why}")
}

#[test]
fn a_service_that_does_not_answer() {
    let mut setting = Setting::with("no_answer", OnDrift::Ignore);
    setting.limits.things_of_a_reading = NonZeroUsize::MIN;
    setting.carry_out(&first()).unwrap();
    setting.service.forget_what_was_received();

    let run = setting.begun(&second());
    let run = setting.after_one_request(run);
    let message = message_after(run, AnswerOfAReading::NotKnown);

    assert_eq!(message, not_read("the service gave no answer"));
    assert_eq!(setting.fields_of("shop.a"), "{\"price\": 2}");
    assert_eq!(setting.database.column(THERE), [""; 0]);
    setting.starts_at_once(&second());
    setting.carry_out(&second()).unwrap();
    assert_eq!(
        setting.service.acts(),
        [
            "read shop.a 28(price)",
            "update shop.a",
            "read shop.b 29(price)",
            "update shop.b",
            "read shop.c 30(price)",
            "update shop.c",
        ]
    );
}

#[test]
fn each_other_reading_that_gives_nothing() {
    let first = Migrations::default().then("first", &[&product("a", "name: \"n\"")]);
    let changed = first.then("changed", &[&product("a", "name: \"m\"")]);
    let deleted = first.then("deleted", &[]);
    let things = |name: Found, whole: Option<&str>| {
        AnswerOfAReading::Things(vec![Some(ThingOfTheService {
            fields: [("name".to_owned(), name)].into(),
            whole: whole.map(str::to_owned),
        })])
    };
    let name = || Found::Text("n".to_owned());
    let with_a_null = "it holds the character U+0000";
    let cases = [
        (
            &changed,
            AnswerOfAReading::Refused("too many".to_owned()),
            "the service refused it: too many".to_owned(),
        ),
        (
            &changed,
            things(Found::Text("a\0".to_owned()), None),
            format!("the records cannot keep `name` of `shop.a`: {with_a_null}"),
        ),
        (
            &deleted,
            things(name(), Some("{\"sizes\": [{\"name\": \"\\u0000\"}]}")),
            format!("the records cannot keep the whole of `shop.a`: {with_a_null}"),
        ),
        (
            &deleted,
            things(name(), Some("{\"\\u0000\": 1}")),
            format!("the records cannot keep the whole of `shop.a`: {with_a_null}"),
        ),
        (
            &deleted,
            things(name(), Some("{")),
            "the records cannot keep the whole of `shop.a`: EOF while parsing an object at line 1 column 1".to_owned(),
        ),
        (
            &deleted,
            things(name(), None),
            "the answer lacks the whole of `shop.a`".to_owned(),
        ),
        (
            &changed,
            AnswerOfAReading::Things(vec![Some(ThingOfTheService::default())]),
            "the answer lacks `name` of `shop.a`".to_owned(),
        ),
        (
            &changed,
            AnswerOfAReading::Things(Vec::new()),
            "the answer holds 0 things, and 1 were asked for".to_owned(),
        ),
    ];
    let mut setting = Setting::new("gives_nothing");
    setting.carry_out(&first).unwrap();
    setting.service.forget_what_was_received();

    for (migrations, answer, why) in cases {
        let message = message_after(setting.begun(migrations), answer);

        assert_eq!(message, not_read(&why));
        assert_eq!(setting.database.column(THERE), [""; 0]);
        setting.starts_at_once(migrations);
    }
}

#[test]
fn a_reading_that_fails_while_a_lost_change_is_looked_for() {
    let mut setting = Setting::with("fails_after_a_loss", OnDrift::Ignore);
    setting.carry_out(&first()).unwrap();
    setting.stopped_at(&second(), ("update shop.a", Fate::WithoutAnAnswer));

    setting
        .database
        .let_time_pass(setting.limits.to_go_out + setting.limits.on_its_way);
    let message = message_after(setting.begun(&second()), AnswerOfAReading::NotKnown);

    assert_eq!(message, not_read("the service gave no answer"));
    assert_eq!(setting.database.one(THERE), "shop.a 1");
    setting.carry_out(&second()).unwrap();
    assert_eq!(
        setting.kept(),
        ["a", "b", "c"].map(|name| format!("shop.{name} price 1 of the tool 0002_second"))
    );
}
