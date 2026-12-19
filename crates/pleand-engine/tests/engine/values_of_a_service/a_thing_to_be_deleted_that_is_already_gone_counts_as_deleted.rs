use pleand_state::OnDrift;

use crate::migrations::{product, Migrations};
use crate::setting::Setting;

#[test]
fn a_product_that_a_person_deleted_and_that_the_files_give_up() {
    let other = |fields: &str| product("other", fields);
    let first = Migrations::default().then("first", &[&product("a", "price: 1"), &other("")]);
    let deleted = first.then("deleted", &[&other("")]);
    let changed_and_deleted = first
        .then("changed", &[&product("a", "price: 2"), &other("stock: 1")])
        .then("deleted", &[&other("")]);
    for (name, on_drift) in [
        ("fail", OnDrift::Fail),
        ("revert", OnDrift::Revert),
        ("ignore", OnDrift::Ignore),
    ] {
        for (steps, migrations) in [(1, &deleted), (2, &changed_and_deleted)] {
            let mut setting = Setting::with(&format!("given_up_{name}_{steps}"), on_drift);
            setting.carry_out(&first).unwrap();
            setting.a_person_deletes("shop.a");
            setting.service.forget_what_was_received();

            setting.carry_out(migrations).unwrap();

            let received = setting.service.received_in_short();
            assert_eq!(received, vec!["update shop.other"; steps - 1]);
            let is_there = "select is_there::text from pleand.things where address = 'shop.a'";
            assert_eq!(setting.database.one(is_there), "false");
            let kept_of_it = "select address from pleand.kept where address = 'shop.a'";
            assert_eq!(setting.database.column(kept_of_it), [""; 0]);
        }
    }
}
