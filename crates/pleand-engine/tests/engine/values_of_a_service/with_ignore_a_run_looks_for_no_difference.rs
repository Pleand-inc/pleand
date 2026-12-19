use pleand_engine::Value;
use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::service::text;
use crate::setting::Setting;

#[test]
fn a_value_that_a_person_changed() {
    let with_the_price = |price: i64| {
        [
            product("a", &format!("name: \"n\", price: {price}")),
            product("b", "price: 1"),
        ]
    };
    let lines = with_the_price(1);
    let first = Migrations::default().then("first", &lines.each_ref().map(String::as_str));
    let lines = with_the_price(2);
    let second = first.then("second", &lines.each_ref().map(String::as_str));
    let mut setting = Setting::with("ignored", OnDrift::Ignore);
    setting.carry_out(&first).unwrap();
    setting.service.forget_what_was_received();
    setting.a_person_sets("shop.a", ("name", text("by hand")));

    setting.carry_out(&second).unwrap();

    assert_eq!(
        setting.service.acts(),
        ["read shop.a 28(price)", "update shop.a"]
    );
    assert_eq!(setting.service.changes_of("price"), [Value::Int(2)]);
    assert_eq!(setting.service.changes_of("name"), []);
    assert_eq!(setting.kept(), ["shop.a price 1 of the tool 0002_second"]);
    let products = setting.service.fields_of_each("Product");
    assert_eq!(products[0]["name"], text("by hand"));
}
