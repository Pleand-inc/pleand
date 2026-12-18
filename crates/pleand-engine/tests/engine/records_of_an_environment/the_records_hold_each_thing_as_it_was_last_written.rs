use crate::migrations::{Migrations, TOPS};
use crate::setting::Setting;

#[test]
fn a_product_in_a_category() {
    let mut setting = Setting::new("in_a_category");

    setting.carry_out(&Migrations::of_the_example()).unwrap();

    let columns = [
        ("provider", "cafe24"),
        ("type", "Product"),
        ("after", "0002_tees"),
        ("is_there::text", "true"),
        ("assigned::text", "{\"number\": 29}"),
        ("fields ->> 'name'", "기본 셔츠"),
        ("jsonb_typeof(fields -> 'price')", "number"),
        ("fields ->> 'price'", "13000"),
        ("fields ->> 'category'", "{\"number\": 28}"),
        ("jsonb_object_length(fields)::text", "4"),
    ];
    for (column, value) in columns {
        let column = column.replace(
            "jsonb_object_length(fields)",
            "(select count(*) from jsonb_object_keys(fields))",
        );
        let query = format!("select {column} from pleand.things where address = 'shop.shirt'");
        assert_eq!(setting.database.one(&query), value, "{column}");
    }
}

#[test]
fn a_thing_that_is_renamed_changed_and_deleted() {
    let product = |name: &str, fields: &str| format!("shop.{name} cafe24::Product {{ {fields} }}");
    let first = Migrations::default().then("first", &[&product("old", "price: 1, stock: 5")]);
    let renamed = first.then_renamed(
        "renamed",
        (
            &[("shop.old", "shop.new")],
            &[&product("new", "price: 1, stock: 5")],
        ),
    );
    let changed = renamed.then("changed", &[&product("new", "price: 2")]);
    let deleted = changed.then("deleted", &[]);
    let mut setting = Setting::new("renamed");
    setting.carry_out(&first).unwrap();

    let row = "select address || ' ' || fields::text || ' ' || is_there::text || ' ' || after
        from pleand.things";
    let after_each = [renamed, changed, deleted].map(|migrations| {
        setting.carry_out(&migrations).unwrap();
        setting.database.one(row)
    });

    assert_eq!(
        after_each,
        [
            "shop.new {\"price\": 1, \"stock\": 5} true 0002_renamed",
            "shop.new {\"price\": 2} true 0003_changed",
            "shop.new {\"price\": 2} false 0004_deleted",
        ]
    );
}

#[test]
fn a_secret_in_a_field() {
    let with_a_secret = TOPS.replace(" }", ", key: secret(\"KEY\") }");
    let migrations = Migrations::default().then("first", &[&with_a_secret]);
    let mut setting = Setting::new("secret");

    setting.carry_out(&migrations).unwrap();

    assert_eq!(
        setting
            .database
            .one("select fields ->> 'key' from pleand.things"),
        "{\"secret\": \"KEY\"}"
    );
}
