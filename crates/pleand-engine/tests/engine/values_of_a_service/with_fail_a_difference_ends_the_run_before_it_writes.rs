use std::thread;
use std::time::Duration;

use pleand_engine::Value;

use crate::migrations::{product, Migrations};
use crate::service::text;
use crate::setting::{message_of_the_end, reading, Setting};

const THINGS: &str = "select row_to_json(things)::text from pleand.things order by address";

fn first() -> Migrations {
    let products = ["a", "b", "c"].map(|name| product(name, "name: \"n\", price: 1"));
    Migrations::default().then("first", &products.each_ref().map(String::as_str))
}

#[test]
fn two_values_that_a_person_changed() {
    let second = first().then(
        "second",
        &[
            &product("a", "name: \"n\", price: 1"),
            &product("b", "name: \"n\", price: 1"),
            &product("c", "name: \"n\", price: 2"),
        ],
    );
    let mut setting = Setting::new("two_changed");
    setting.carry_out(&first()).unwrap();
    setting.service.forget_what_was_received();
    setting.a_person_sets("shop.b", ("name", text("by hand")));
    setting.a_person_sets("shop.a", ("price", Value::Int(5)));
    let rows = setting.database.column(THINGS);

    let message = setting.message_of_a_run(&second);

    assert_eq!(
        message,
        "the service is not as the tool left it:
  shop.a price: the tool wrote 1, and the service has 5
  shop.b name: the tool wrote \"n\", and the service has \"by hand\""
    );
    assert_eq!(setting.service.received_in_short(), [""; 0]);
    assert_eq!(setting.database.column(THINGS), rows);
    setting.starts_at_once(&second);
}

#[test]
fn a_change_by_hand_while_the_run_is_at_work() {
    let second = first().then(
        "second",
        &[
            &product("a", "name: \"n\", price: 2"),
            &product("b", "name: \"n\", price: 2"),
            &product("c", "name: \"n\", price: 1"),
        ],
    );
    let mut setting = Setting::new("at_work_by_hand");
    setting.carry_out(&first()).unwrap();
    setting.service.forget_what_was_received();
    setting.limits.age_of_a_reading = Duration::from_secs(1);

    let run = setting.begun(&second);
    let run = setting.after_one_request(run);
    setting.a_person_sets("shop.b", ("price", Value::Int(5)));
    thread::sleep(setting.limits.age_of_a_reading);
    let reading = reading(run);
    let answer = setting.service.read(reading.what());

    assert_eq!(
        message_of_the_end(reading.answered(answer)),
        "the service is not as the tool left it:\n  shop.b price: the tool wrote 1, and the service has 5"
    );
    assert_eq!(setting.service.received_in_short(), ["update shop.a"]);
    assert_eq!(
        setting.fields_of("shop.a"),
        "{\"name\": \"n\", \"price\": 2}"
    );
    assert_eq!(
        setting.fields_of("shop.b"),
        "{\"name\": \"n\", \"price\": 1}"
    );
    setting.starts_at_once(&second);
}

#[test]
fn nothing_to_carry_out() {
    let mut setting = Setting::new("nothing_with_fail");
    setting.carry_out(&first()).unwrap();
    setting.a_person_sets("shop.a", ("price", Value::Int(5)));

    assert_eq!(
        setting.message_of_a_run(&first()),
        "the service is not as the tool left it:\n  shop.a price: the tool wrote 1, and the service has 5"
    );
}
