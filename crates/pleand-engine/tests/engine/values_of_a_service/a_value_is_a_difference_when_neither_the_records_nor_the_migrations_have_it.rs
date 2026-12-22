use pleand_engine::Value;
use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::service::numbered;
use crate::setting::Setting;

const BOTH: [(&str, OnDrift); 2] = [("fail", OnDrift::Fail), ("revert", OnDrift::Revert)];

fn first() -> Migrations {
    Migrations::default().then("first", &[&product("a", "name: \"a\", price: 12000")])
}

#[test]
fn a_change_that_a_person_took_over_into_the_files() {
    let taken_over = first().then("price", &[&product("a", "name: \"a\", price: 15000")]);
    let mut setting = Setting::new("taken_over");
    setting.carry_out(&first()).unwrap();
    setting.a_person_sets("shop.a", ("price", Value::Int(15000)));

    setting.carry_out(&taken_over).unwrap();

    setting.carry_out(&taken_over).unwrap();
}

#[test]
fn a_value_that_nobody_changed() {
    let second = first().then("price", &[&product("a", "name: \"a\", price: 13000")]);
    for (name, on_drift) in BOTH {
        let mut setting = Setting::with(&format!("nobody_{name}"), on_drift);
        setting.carry_out(&first()).unwrap();
        setting.service.forget_what_was_received();

        setting.carry_out(&second).unwrap();

        assert_eq!(setting.service.received_in_short(), ["update shop.a"]);
    }
}

#[test]
fn a_field_that_the_migrations_begin_to_manage_with_fail() {
    let with_stock = first().then(
        "stock",
        &[&product("a", "name: \"a\", price: 12000, stock: 10")],
    );
    let mut setting = Setting::new("begins_with_fail");
    setting.carry_out(&first()).unwrap();
    setting.a_person_sets("shop.a", ("stock", Value::Int(7)));

    setting.carry_out(&with_stock).unwrap();

    assert_eq!(setting.kept(), ["shop.a stock 7 of a person 0002_stock"]);
}

#[test]
fn the_ways_to_let_a_change_stand() {
    let given_up = first().then("given_up", &[&product("a", "name: \"a\"")]);
    let deleted = first().then("deleted", &[]);
    let whole = "shop.a {\"name\": \"a\", \"price\": 5} of a person 0002_deleted";
    for (name, migrations, kept) in [
        ("given_up", given_up, None),
        ("deleted", deleted, Some(whole.to_owned())),
    ] {
        let mut setting = Setting::new(&format!("stands_{name}"));
        setting.carry_out(&first()).unwrap();
        setting.a_person_sets("shop.a", ("price", Value::Int(5)));

        setting.carry_out(&migrations).unwrap();

        assert_eq!(setting.kept().pop(), kept);
        let price = setting.service.fields_of_each("Product");
        let price = price.first().map(|fields| fields["price"].clone());
        assert_eq!(price, kept.is_none().then_some(Value::Int(5)));
    }
}

#[test]
fn what_is_not_compared_with_revert() {
    let given_up = first().then("given_up", &[&product("a", "name: \"a\"")]);
    let deleted = first().then("deleted", &[]);
    let with_stock = first().then(
        "stock",
        &[&product("a", "name: \"a\", price: 12000, stock: 10")],
    );
    for (name, migrations, by_a_person, received) in [
        ("given_up", given_up, ("price", 5), &[][..]),
        ("deleted", deleted, ("price", 5), &["delete shop.a"]),
        ("stock", with_stock, ("stock", 7), &["update shop.a"]),
    ] {
        let mut setting = Setting::with(&format!("not_compared_{name}"), OnDrift::Revert);
        setting.carry_out(&first()).unwrap();
        setting.service.forget_what_was_received();
        let (field, value) = by_a_person;
        setting.a_person_sets("shop.a", (field, Value::Int(value)));

        setting.carry_out(&migrations).unwrap();

        assert_eq!(setting.service.received_in_short(), received);
        assert_eq!(setting.service.changes_of("price"), []);
    }
}

#[test]
fn a_product_that_was_moved_to_another_category() {
    let migrations = Migrations::default().then(
        "first",
        &[
            "shop.tops cafe24::Category { name: \"tops\" }",
            &product("a", "category: shop.tops"),
        ],
    );
    let [fails, reverts] = BOTH.map(|(name, on_drift)| {
        let mut setting = Setting::with(&format!("moved_{name}"), on_drift);
        setting.carry_out(&migrations).unwrap();
        let other = setting.service.gets_of_a_person("Category", &[]);
        setting.a_person_sets("shop.a", ("category", Value::Thing(numbered(other))));
        let end = setting
            .carry_out(&migrations)
            .map_err(|stop| stop.message());
        (end, setting.service.fields_of_each("Product").remove(0))
    });

    assert_eq!(
        fails.0.unwrap_err(),
        "the service is not as the tool left it:\n  shop.a category: the tool wrote { number: 28 }, and the service has { number: 30 }"
    );
    assert_eq!(fails.1["category"], Value::Thing(numbered(30)));
    assert_eq!(reverts.0, Ok(()));
    assert_eq!(reverts.1["category"], Value::Thing(numbered(28)));
}

#[test]
fn a_sale_that_a_person_stopped() {
    let products = ["a", "b"].map(|name| product(name, "selling: true"));
    let on_sale = Migrations::default().then("first", &products.each_ref().map(String::as_str));
    let [fails, reverts] = BOTH.map(|(name, on_drift)| {
        let mut setting = Setting::with(&format!("sale_{name}"), on_drift);
        setting.carry_out(&on_sale).unwrap();
        setting.a_person_sets("shop.b", ("selling", Value::Bool(false)));
        setting.service.forget_what_was_received();
        let end = setting.carry_out(&on_sale).map_err(|stop| stop.message());
        (end, setting.service)
    });

    assert_eq!(
        fails.0.unwrap_err(),
        "the service is not as the tool left it:\n  shop.b selling: the tool wrote true, and the service has false"
    );
    assert_eq!(fails.1.received_in_short(), [""; 0]);
    assert_eq!(reverts.0, Ok(()));
    assert_eq!(reverts.1.received_in_short(), ["update shop.b"]);
    assert_eq!(reverts.1.changes_of("selling"), [Value::Bool(true)]);
}
