use std::thread;
use std::time::Duration;

use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::setting::{message_of_the_end, reading, Setting};

const GONE: &str =
    "the service is not as the tool left it:\n  shop.b: the service has no such thing";

fn with_prices(a: i64, b: i64) -> [String; 2] {
    [("a", a), ("b", b)].map(|(name, price)| product(name, &format!("price: {price}")))
}

fn first() -> Migrations {
    Migrations::default().then("first", &with_prices(1, 1).each_ref().map(String::as_str))
}

#[test]
fn a_product_that_is_gone_when_its_change_comes() {
    let both = first().then("both", &with_prices(2, 2).each_ref().map(String::as_str));

    let mut while_at_work = Setting::new("gone_at_work");
    while_at_work.carry_out(&first()).unwrap();
    while_at_work.limits.age_of_a_reading = Duration::from_secs(1);
    while_at_work.service.forget_what_was_received();
    let run = while_at_work.begun(&both);
    let run = while_at_work.after_one_request(run);
    while_at_work.a_person_deletes("shop.b");
    thread::sleep(while_at_work.limits.age_of_a_reading);
    let reading = reading(run);
    let answer = while_at_work.service.read(reading.what());
    assert_eq!(message_of_the_end(reading.answered(answer)), GONE);

    let mut before = Setting::with("gone_before", OnDrift::Ignore);
    before.carry_out(&first()).unwrap();
    before.service.forget_what_was_received();
    before.a_person_deletes("shop.b");
    assert_eq!(before.message_of_a_run(&both), GONE);

    for setting in [while_at_work, before] {
        assert_eq!(setting.service.received_in_short(), ["update shop.a"]);
        assert_eq!(setting.fields_of("shop.b"), "{\"price\": 1}");
        setting.starts_at_once(&both);
    }
}

#[test]
fn a_product_that_a_person_deleted() {
    let second = first().then("second", &with_prices(2, 1).each_ref().map(String::as_str));
    for (name, on_drift) in [
        ("fail", OnDrift::Fail),
        ("revert", OnDrift::Revert),
        ("ignore", OnDrift::Ignore),
    ] {
        let mut setting = Setting::with(&format!("gone_{name}"), on_drift);
        setting.carry_out(&first()).unwrap();
        setting.a_person_deletes("shop.b");
        setting.service.forget_what_was_received();

        if on_drift == OnDrift::Ignore {
            setting.carry_out(&second).unwrap();
        } else {
            assert_eq!(setting.message_of_a_run(&second), GONE);
            assert_eq!(setting.service.received_in_short(), [""; 0]);
        }
    }
}
