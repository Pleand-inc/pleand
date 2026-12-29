use pleand_engine::{Body, Value};

use crate::migrations::{Migrations, TOPS};
use crate::service::{numbered, text};
use crate::setting::Setting;

const NEW: &str = "shop.new cafe24::Category { name: \"신상\" }";

#[test]
fn a_product_that_gets_another_category_and_is_deleted() {
    let shirt = |category: &str| {
        format!("shop.shirt cafe24::Product {{ code: \"SHIRT\", category: shop.{category} }}")
    };
    let categories = Migrations::default().then("first", &[TOPS, NEW]);
    let made = categories.then("made", &[TOPS, NEW, &shirt("tops")]);
    let moved = made.then("moved", &[TOPS, NEW, &shirt("new")]);
    let deleted = moved.then("deleted", &[TOPS, NEW]);
    let mut setting = Setting::new("another_category");
    let (tops, new, product) = (numbered(28), numbered(29), numbered(105));
    setting.carry_out(&categories).unwrap();
    assert_eq!(
        setting.service.received_in_short(),
        ["create shop.tops", "create shop.new"]
    );
    setting.service.forget_what_was_received();
    setting.service.gives_next(105);

    for migrations in [made, moved, deleted] {
        setting.carry_out(&migrations).unwrap();
    }

    let bodies: Vec<&Body> = setting
        .service
        .received()
        .iter()
        .map(|request| &request.body)
        .collect();
    let category = |thing| ("category".to_owned(), Value::Thing(thing));
    assert_eq!(
        bodies,
        [
            &Body::Create {
                fields: vec![("code".to_owned(), text("SHIRT")), category(tops)]
            },
            &Body::Update {
                thing: product.clone(),
                fields: vec![category(new)]
            },
            &Body::Delete { thing: product }
        ]
    );
}

#[test]
fn a_secret_in_a_request() {
    let migrations = Migrations::default().then(
        "first",
        &["shop.tops cafe24::Category { key: secret(\"KEY_OF_NO_VARIABLE\") }"],
    );
    let mut setting = Setting::new("secret_in_a_request");

    setting.carry_out(&migrations).unwrap();

    assert_eq!(
        setting.service.received()[0].body,
        Body::Create {
            fields: vec![(
                "key".to_owned(),
                Value::Secret("KEY_OF_NO_VARIABLE".to_owned())
            )]
        }
    );
}
