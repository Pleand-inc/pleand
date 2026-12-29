use pleand_engine::Value;
use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::setting::{Fate, Setting};

const OF_THE_PRODUCT: &str =
    "select concat_ws(' ', address, field, value::text, is_of_the_tool::text, migration)
from pleand.kept where (made_in, made_at) = ('0001_first', 'shop.a') order by written_at";

fn first() -> Migrations {
    Migrations::default().then("first", &[&product("a", "price: 1")])
}

#[test]
fn the_history_of_a_price() {
    let second = first().then("second", &[&product("a", "price: 2")]);
    let deleted = second.then("deleted", &[]);
    let mut setting = Setting::with("history", OnDrift::Revert);
    setting.carry_out(&first()).unwrap();
    setting.carry_out(&second).unwrap();
    setting.a_person_sets("shop.a", ("price", Value::Int(5)));
    setting.carry_out(&second).unwrap();

    setting.carry_out(&deleted).unwrap();

    assert_eq!(
        setting.database.column(OF_THE_PRODUCT),
        [
            "shop.a price 1 true 0002_second",
            "shop.a price 5 false 0002_second",
            "shop.a {\"price\": 2} true 0003_deleted",
        ]
    );
}

#[test]
fn a_reference_and_an_empty_field() {
    let categories = ["one", "two"].map(|name| format!("shop.{name} cafe24::Category {{ }}"));
    let with = |fields: &str| {
        let [one, two] = &categories;
        [one.clone(), two.clone(), product("z", fields)]
    };
    let lines = with("category: shop.one");
    let first = Migrations::default().then("first", &lines.each_ref().map(String::as_str));
    let lines = with("category: shop.two, stock: 4");
    let moved = first.then("moved", &lines.each_ref().map(String::as_str));
    let mut setting = Setting::new("reference_and_empty");
    setting.carry_out(&first).unwrap();

    setting.carry_out(&moved).unwrap();

    assert_eq!(
        setting
            .database
            .column("select field || ' ' || value::text from pleand.kept order by place"),
        ["category {\"number\": 28}", "stock null"]
    );
}

#[test]
fn a_thing_that_was_renamed() {
    let second = first().then("second", &[&product("a", "price: 2")]);
    let renamed = second.then_renamed(
        "renamed",
        (&[("shop.a", "shop.b")], &[&product("b", "price: 2")]),
    );
    let third = renamed.then("third", &[&product("b", "price: 3")]);
    let mut setting = Setting::new("kept_and_renamed");
    for migrations in [first(), second, renamed, third] {
        setting.carry_out(&migrations).unwrap();
    }

    assert_eq!(
        setting.database.column(OF_THE_PRODUCT),
        [
            "shop.a price 1 true 0002_second",
            "shop.b price 2 true 0004_third",
        ]
    );
}

#[test]
fn two_deleted_products_of_which_a_person_changed_one() {
    let products = ["a", "b"].map(|name| product(name, "price: 12000, selling: true"));
    let first = Migrations::default().then("first", &products.each_ref().map(String::as_str));
    let mut setting = Setting::new("two_deleted");
    setting.carry_out(&first).unwrap();
    setting.a_person_sets("shop.b", ("selling", Value::Bool(false)));

    setting.carry_out(&first.then("deleted", &[])).unwrap();

    let mut kept = setting.kept();
    kept.sort();
    assert_eq!(
        kept,
        [
            "shop.a {\"price\": 12000, \"selling\": true} of the tool 0002_deleted",
            "shop.b {\"price\": 12000, \"selling\": false} of a person 0002_deleted",
        ]
    );
}

#[test]
fn a_sale_that_a_person_stopped_and_a_run_that_was_cut() {
    let on_sale = Migrations::default().then("first", &[&product("a", "selling: true")]);
    let mut setting = Setting::with("stopped_and_cut", OnDrift::Revert);
    setting.carry_out(&on_sale).unwrap();
    setting.a_person_sets("shop.a", ("selling", Value::Bool(false)));
    setting.stopped_at(&on_sale, ("update shop.a", Fate::CutBefore));

    setting.carry_out(&on_sale).unwrap();

    let products = setting.service.fields_of_each("Product");
    assert_eq!(products[0]["selling"], Value::Bool(true));
    assert_eq!(setting.fields_of("shop.a"), "{\"selling\": true}");
    assert_eq!(
        setting.kept(),
        ["shop.a selling false of a person 0001_first"]
    );
    let kind = "select jsonb_typeof(value) from pleand.kept";
    assert_eq!(setting.database.one(kind), "boolean");
}
