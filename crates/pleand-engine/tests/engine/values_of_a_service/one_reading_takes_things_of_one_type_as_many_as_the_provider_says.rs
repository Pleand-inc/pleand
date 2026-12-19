use std::num::NonZeroUsize;

use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::setting::{message_of_the_refusal_to_begin, reading, shop, Fate, Setting, LIMITS};

#[test]
fn five_products_and_two_categories() {
    let other = "warehouse.z cafe24::Product { price: 6 }";
    let migrations = Migrations::default().then(
        "first",
        &[
            &product("a", "price: 1"),
            "shop.b cafe24::Category { name: \"b\" }",
            &product("c", "price: 2"),
            "shop.d cafe24::Category { name: \"d\" }",
            &product("e", "price: 3"),
            &product("f", "price: 4"),
            &product("g", "price: 5"),
            other,
        ],
    );
    let mut setting = Setting::new("five_products");
    let mut warehouse = shop();
    warehouse.name = "warehouse".to_owned();
    setting.environment.targets.push(warehouse);
    setting.limits.things_of_a_reading = NonZeroUsize::new(3).unwrap();
    setting.carry_out(&migrations).unwrap();
    setting.service.forget_what_was_received();

    setting.carry_out(&migrations).unwrap();

    assert_eq!(
        setting.service.acts(),
        [
            "read shop.b 29(name), shop.d 31(name)",
            "read shop.a 28(price), shop.c 30(price), shop.e 32(price)",
            "read shop.f 33(price), shop.g 34(price)",
            "read warehouse.z 35(price)",
        ]
    );
}

#[test]
fn things_of_two_types_that_a_step_changes() {
    let lines = |price: i64| {
        [
            product("a", &format!("price: {price}")),
            format!("shop.b cafe24::Category {{ name: \"{price}\" }}"),
            product("c", &format!("price: {price}")),
        ]
    };
    let first = Migrations::default().then("first", &lines(1).each_ref().map(String::as_str));
    let second = first.then("second", &lines(2).each_ref().map(String::as_str));
    let mut setting = Setting::with("two_types", OnDrift::Ignore);
    setting.carry_out(&first).unwrap();
    setting.service.forget_what_was_received();

    setting.carry_out(&second).unwrap();

    let acts = setting.service.acts().iter();
    let readings: Vec<&String> = acts.filter(|act| act.starts_with("read")).collect();
    assert_eq!(
        readings,
        [
            "read shop.a 28(price), shop.c 30(price)",
            "read shop.b 29(name)"
        ]
    );
}

#[test]
fn another_run_beside_many_readings() {
    let products = ["a", "b", "c"].map(|name| product(name, "price: 1"));
    let products = products.each_ref().map(String::as_str);
    let migrations = Migrations::default().then("first", &products);
    let mut setting = Setting::new("many_readings");
    setting.limits.things_of_a_reading = NonZeroUsize::MIN;
    setting.carry_out(&migrations).unwrap();
    let nearly_all_the_time = LIMITS.on_its_way;

    let mut run = setting.begun(&migrations);
    for _ in products {
        let reading = reading(run);
        setting.database.let_time_pass(nearly_all_the_time);
        let beside = setting.read(&migrations).unwrap();
        assert_eq!(
            message_of_the_refusal_to_begin(beside.begin(LIMITS)),
            "another run is at work in this environment"
        );
        let answer = setting.service.read(reading.what());
        run = reading.answered(answer);
    }

    setting.go_on(run, |_| Fate::Answered).unwrap();
}
