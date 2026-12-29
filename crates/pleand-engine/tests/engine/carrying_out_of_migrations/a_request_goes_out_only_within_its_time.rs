#![cfg(test)]

use std::thread;
use std::time::Duration;

use pleand_engine::{Limits, Sending, Value};
use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::setting::{message_of_the_end, reading, sending, Fate, Setting};

const LIMITS: Limits = Limits {
    to_go_out: Duration::from_millis(400),
    ..crate::setting::LIMITS
};

const REQUEST: &str = "select kind || ' ' || address from pleand.request";
const TIME_OF_THE_REQUEST: &str = "select written_at::text from pleand.request";

fn after_its_time(sending: Sending) -> Sending {
    assert!(sending.request_within_its_time().is_some());
    thread::sleep(LIMITS.to_go_out);
    assert!(sending.request_within_its_time().is_none());
    sending
}

#[test]
fn a_computer_that_slept_before_a_request_went_out() {
    let mut setting = Setting::new("slept");
    setting.limits = LIMITS;
    let migrations = Migrations::default().then("first", &["shop.shirt cafe24::Product { }"]);
    let slept = after_its_time(sending(setting.begun(&migrations)));
    let first_time = setting.database.one(TIME_OF_THE_REQUEST);

    let again = sending(slept.did_not_go_out());

    assert_eq!(setting.database.one(REQUEST), "create shop.shirt");
    assert!(setting.database.one(TIME_OF_THE_REQUEST) > first_time);
    setting
        .go_on(again.did_not_go_out(), |_| Fate::Answered)
        .unwrap();
    assert_eq!(setting.service.received_in_short(), ["create shop.shirt"]);
}

#[test]
fn a_computer_that_slept_before_a_change_or_a_deletion_went_out() {
    let first = Migrations::default().then("first", &[&product("a", "price: 1")]);
    let changed = first.then("changed", &[&product("a", "price: 2")]);
    let deleted = first.then("deleted", &[]);
    for (name, migrations, reading) in [
        ("update", changed, "read shop.a 28(price)"),
        ("delete", deleted, "read shop.a 28(whole price)"),
    ] {
        let mut setting = Setting::with(&format!("slept_{name}"), OnDrift::Ignore);
        setting.limits = LIMITS;
        setting.carry_out(&first).unwrap();
        setting.service.forget_what_was_received();

        let run = setting.begun(&migrations);
        let slept = after_its_time(setting.read_before_a_request(run));
        setting
            .go_on(slept.did_not_go_out(), |_| Fate::Answered)
            .unwrap();

        let request = format!("{name} shop.a");
        assert_eq!(setting.service.acts(), [reading, reading, &request]);
    }
}

#[test]
fn a_value_that_a_person_set_while_the_computer_slept() {
    let first = Migrations::default().then("first", &[&product("a", "price: 1")]);
    let changed = first.then("changed", &[&product("a", "price: 2")]);
    let mut setting = Setting::new("set_while_it_slept");
    setting.limits = LIMITS;
    setting.carry_out(&first).unwrap();

    let run = setting.begun(&changed);
    let slept = after_its_time(setting.read_before_a_request(run));
    setting.a_person_sets("shop.a", ("price", Value::Int(5)));
    let again = reading(slept.did_not_go_out());
    let answer = setting.service.read(again.what());

    assert_eq!(
        message_of_the_end(again.answered(answer)),
        "the service is not as the tool left it:\n  shop.a price: the tool wrote 1, and the service has 5"
    );
    assert_eq!(setting.database.column(REQUEST), [""; 0]);
    assert_eq!(setting.kept(), [""; 0]);
}
