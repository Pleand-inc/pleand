use pleand_engine::Value;
use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::service::text;
use crate::setting::{Fate, Setting};

const PRICE_OF_A_PERSON: &str = "shop.a price 5 of a person 0001_first";

fn first() -> Migrations {
    let products = ["a", "b"].map(|name| product(name, "name: \"n\", price: 1"));
    Migrations::default().then("first", &products.each_ref().map(String::as_str))
}

#[test]
fn a_thing_that_is_changed_and_one_that_is_not() {
    let second = first().then(
        "second",
        &[
            &product("a", "name: \"n\", price: 2"),
            &product("b", "name: \"n\", price: 1"),
        ],
    );
    let mut setting = Setting::with("changed_and_not", OnDrift::Revert);
    setting.carry_out(&first()).unwrap();
    setting.service.forget_what_was_received();
    setting.a_person_sets("shop.a", ("name", text("of a")));
    setting.a_person_sets("shop.b", ("name", text("of b")));

    setting.carry_out(&second).unwrap();

    assert_eq!(
        setting.service.received_in_short(),
        ["update shop.b", "update shop.a"]
    );
    assert_eq!(setting.service.changes_of("name"), [text("n"), text("n")]);
    assert_eq!(setting.service.changes_of("price"), [Value::Int(2)]);
    assert_eq!(
        setting.kept(),
        [
            "shop.b name \"of b\" of a person 0001_first",
            "shop.a name \"of a\" of a person 0002_second",
            "shop.a price 1 of the tool 0002_second",
        ]
    );
}

#[test]
fn nothing_to_carry_out() {
    let mut setting = Setting::with("nothing_with_revert", OnDrift::Revert);
    setting.carry_out(&first()).unwrap();
    setting.a_person_sets("shop.a", ("price", Value::Int(5)));
    setting.service.forget_what_was_received();

    setting.carry_out(&first()).unwrap();
    setting.carry_out(&first()).unwrap();

    assert_eq!(setting.service.changes_of("price"), [Value::Int(1)]);
    assert_eq!(setting.service.received().len(), 1);
}

#[test]
fn a_run_that_is_cut_while_it_writes_back() {
    for (name, fate) in [("before", Fate::CutBefore), ("after", Fate::CutAfter)] {
        let mut setting = Setting::with(&format!("back_{name}"), OnDrift::Revert);
        setting.carry_out(&first()).unwrap();
        setting.a_person_sets("shop.a", ("price", Value::Int(5)));
        setting.stopped_at(&first(), ("update shop.a", fate));

        setting.carry_out(&first()).unwrap();

        let prices = setting.service.fields_of_each("Product");
        assert_eq!(prices[0]["price"], Value::Int(1));
        assert_eq!(setting.kept(), [PRICE_OF_A_PERSON]);
    }
}
