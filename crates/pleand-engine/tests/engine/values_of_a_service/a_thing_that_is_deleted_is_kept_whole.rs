use pleand_engine::Value;

use crate::migrations::{product, Migrations};
use crate::service::text;
use crate::setting::{Fate, Setting};

const THERE: &str = "select there::text from pleand.request";
const DELETION: &str = "delete shop.a";

fn made_and_deleted() -> (Migrations, Migrations) {
    let first = Migrations::default().then("first", &[&product("a", "price: 1")]);
    let deleted = first.then("deleted", &[]);
    (first, deleted)
}

#[test]
fn a_product_with_a_field_that_is_not_managed() {
    let (first, deleted) = made_and_deleted();
    for (name, price, whose) in [("left", 1, "the tool"), ("changed", 5, "a person")] {
        let mut setting = Setting::new(&format!("whole_{name}"));
        setting.carry_out(&first).unwrap();
        setting.a_person_sets("shop.a", ("description", text("soft")));
        setting.a_person_sets("shop.a", ("price", Value::Int(price)));

        setting.carry_out(&deleted).unwrap();

        let whole = format!("{{\"price\": {price}, \"description\": \"soft\"}}");
        assert_eq!(
            setting.kept(),
            [format!("shop.a {whole} of {whose} 0002_deleted")]
        );
        let is_of_now = "select (now() - written_at < interval '1 minute')::text from pleand.kept";
        assert_eq!(setting.database.one(is_of_now), "true");
    }
}

#[test]
fn a_deletion_that_does_not_happen() {
    let (first, deleted) = made_and_deleted();
    let whole = "[{\"field\": null, \"value\": {\"price\": 1}, \"is_secret\": false, \"is_of_the_tool\": true}]";
    for (name, fate, there) in [
        ("refused", Fate::Refused("no"), None),
        ("cut", Fate::CutBefore, Some(whole.to_owned())),
    ] {
        let mut setting = Setting::new(&format!("deletion_{name}"));
        setting.carry_out(&first).unwrap();

        setting.stopped_at(&deleted, (DELETION, fate));

        assert_eq!(setting.kept(), [""; 0]);
        assert_eq!(setting.database.column(THERE).pop(), there);
    }
}

#[test]
fn a_thing_with_a_secret_that_the_service_shows() {
    let category = "shop.c cafe24::Category { name: \"c\" }";
    let first = Migrations::default().then("first", &[category]);
    let mut setting = Setting::new("secret_of_the_service");
    setting.carry_out(&first).unwrap();
    setting.a_person_sets("shop.c", ("key", text("not to be kept")));

    setting.carry_out(&first.then("deleted", &[])).unwrap();

    assert_eq!(
        setting.kept(),
        ["shop.c {\"name\": \"c\"} of the tool 0002_deleted"]
    );
    let rows = setting.database.every_row().concat();
    assert!(!rows.contains("not to be kept"), "{rows}");
}
