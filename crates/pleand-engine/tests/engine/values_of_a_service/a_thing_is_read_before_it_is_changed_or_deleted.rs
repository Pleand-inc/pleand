use std::thread;
use std::time::Duration;

use pleand_engine::{Act, Limits};
use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::setting::{self, reading, Fate, Setting};

const LIMITS: Limits = Limits {
    age_of_a_reading: Duration::from_secs(1),
    ..setting::LIMITS
};

const LONGER_THAN_A_READING_LASTS: Duration = Duration::from_millis(1100);

fn one_to_be_changed_and_one_to_be_deleted() -> (Migrations, Migrations) {
    let first = Migrations::default().then(
        "first",
        &[
            &product("changed", "price: 1"),
            &product("gone", "price: 1"),
        ],
    );
    let second = first.then(
        "second",
        &[
            &product("changed", "price: 2"),
            &product("made", "price: 1"),
        ],
    );
    (first, second)
}

#[test]
fn a_change_a_deletion_and_a_making() {
    let (first, second) = one_to_be_changed_and_one_to_be_deleted();
    let mut setting = Setting::with("read_before", OnDrift::Ignore);
    setting.carry_out(&first).unwrap();
    setting.service.forget_what_was_received();

    setting.carry_out(&second).unwrap();

    assert_eq!(
        setting.service.acts(),
        [
            "create shop.made",
            "read shop.changed 28(price), shop.gone 29(whole price)",
            "update shop.changed",
            "delete shop.gone",
        ]
    );
}

#[test]
fn a_reading_that_is_too_old() {
    let (first, second) = one_to_be_changed_and_one_to_be_deleted();
    for (name, time, count) in [
        ("slow_answer", LONGER_THAN_A_READING_LASTS, 1),
        ("quick_answer", Duration::ZERO, 0),
    ] {
        let mut setting = Setting::with(name, OnDrift::Ignore);
        setting.limits = LIMITS;
        setting.carry_out(&first).unwrap();

        setting
            .carry_out_with(&second, |request| {
                if request.address.name == "changed" {
                    thread::sleep(time);
                }
                Fate::Answered
            })
            .unwrap();

        let again = ["read shop.gone 29(whole price)", "delete shop.gone"];
        let last = setting.service.acts().last_chunk().unwrap();
        assert_eq!(usize::from(*last == again), count, "{name}");
    }
}

#[test]
fn a_thing_that_gets_two_requests_in_one_run() {
    let other = |fields: &str| product("other", fields);
    let first = Migrations::default().then("first", &[&product("a", "price: 1"), &other("")]);
    let three_steps = first
        .then("second", &[&product("a", "price: 2"), &other("stock: 1")])
        .then("third", &[&product("a", "price: 3"), &other("code: \"C\"")])
        .then("fourth", &[&other("")]);
    let mut setting = Setting::with("two_requests", OnDrift::Ignore);
    setting.carry_out(&first).unwrap();
    setting.service.forget_what_was_received();

    setting.carry_out(&three_steps).unwrap();

    assert_eq!(
        setting.service.acts(),
        [
            "read shop.a 28(price), shop.other 29(stock)",
            "update shop.a",
            "update shop.other",
            "read shop.a 28(price), shop.other 29(code)",
            "update shop.a",
            "update shop.other",
            "read shop.a 28(whole price)",
            "delete shop.a",
        ]
    );
}

#[test]
fn a_reading_that_takes_long() {
    let first = Migrations::default().then("first", &[&product("a", "price: 1")]);
    let second = first.then("second", &[&product("a", "price: 2")]);
    let mut setting = Setting::with("takes_long", OnDrift::Ignore);
    setting.limits = LIMITS;
    setting.carry_out(&first).unwrap();

    let slow = reading(setting.begun(&second));
    thread::sleep(LONGER_THAN_A_READING_LASTS);
    let answer = setting.service.read(slow.what());

    assert!(matches!(slow.answered(answer).next(), Ok(Act::Send(_))));
}
