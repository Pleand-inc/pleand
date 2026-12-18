use crate::histories::{category, folder_of, lines_of, plan_of, product, Written};

const SALE: &str = "price: 1";

#[test]
fn an_address_that_gets_another_thing() {
    let sale = [product("sale", SALE)];
    let written = Written::with(&sale).then(&[]).then(&sale);
    assert_eq!(
        written.steps(),
        [
            ["delete shop.sale Product { price: 1 }"],
            ["create shop.sale Product { price: 1 }"]
        ]
    );
}

#[test]
fn an_address_that_gets_another_thing_in_one_migration_that_a_person_wrote() {
    let with_the_price = |price: i64| format!("shop.sale Product {{ price: {price} }}");
    let made = |price: i64| format!("create {}", with_the_price(price));
    let deleted = format!("delete {}", with_the_price(1));
    let migrations = [
        vec![made(1)],
        vec![deleted.clone(), made(2)],
        vec!["update shop.sale { price: 2 => 3 }".to_owned()],
    ];
    let folder = folder_of(
        &migrations,
        &["shop.sale cafe24::Product { price: 3 }".to_owned()],
    );
    let steps = plan_of(&folder, Some("0001_m")).steps;
    let lines: Vec<Vec<String>> = steps.iter().map(lines_of).collect();
    let [_, replaced, changed] = migrations;
    let [deletion, making] = replaced.try_into().unwrap();
    assert_eq!(lines, [vec![making, deletion], changed]);
}

#[test]
fn an_address_that_gets_another_thing_and_is_left_again() {
    let sale = [product("sale", SALE)];
    let written = Written::with(&sale).then(&[]).then(&sale).then(&[]);
    assert_eq!(
        written.only_step(),
        ["delete shop.sale Product { price: 1 }"]
    );
}

#[test]
fn an_address_that_gets_another_thing_after_its_thing_was_renamed() {
    let with_the_last_at = |name: &str| {
        Written::with(&[product("a", SALE)])
            .then_renamed(&[("shop.a", "shop.b")], &[product("b", SALE)])
            .then(&[])
            .then(&[product(name, SALE)])
            .steps()
    };
    assert_eq!(
        with_the_last_at("b"),
        [[
            "create shop.b Product { price: 1 }",
            "delete shop.a Product { price: 1 }"
        ]]
    );
    assert_eq!(
        with_the_last_at("a"),
        [
            ["delete shop.a Product { price: 1 }"],
            ["create shop.a Product { price: 1 }"]
        ]
    );
}

#[test]
fn an_address_whose_first_thing_was_made_in_the_same_step() {
    let written = Written::with(&[])
        .then(&[product("sale", SALE)])
        .then(&[])
        .then(&[category("sale", "")]);
    assert_eq!(written.only_step(), ["create shop.sale Category { }"]);
}

#[test]
fn a_thing_that_is_renamed_to_the_address_of_a_deleted_one() {
    let written = Written::with(&[product("a", SALE), product("b", "price: 2")])
        .then(&[product("b", "price: 2")])
        .then_renamed(&[("shop.b", "shop.a")], &[product("a", "price: 2")]);
    assert_eq!(
        written.steps(),
        [
            ["delete shop.a Product { price: 1 }"],
            ["rename shop.b => shop.a"]
        ]
    );
}

#[test]
fn a_field_that_was_written_and_is_no_longer_managed() {
    let written = Written::with(&[product("a", SALE)])
        .then(&[product("a", "price: 1, stock: 40")])
        .then(&[product("a", SALE)]);
    assert_eq!(
        written.steps(),
        [
            ["update shop.a { stock: unmanaged => 40 }"],
            ["update shop.a { stock: 40 => unmanaged }"]
        ]
    );
}

#[test]
fn a_field_that_is_made_with_a_thing_and_is_no_longer_managed() {
    let written = Written::with(&[])
        .then(&[product("a", "price: 1, stock: 40")])
        .then(&[product("a", SALE)]);
    assert_eq!(
        written.steps(),
        [
            ["create shop.a Product { price: 1, stock: 40 }"],
            ["update shop.a { stock: 40 => unmanaged }"]
        ]
    );
}

#[test]
fn a_field_that_is_no_longer_managed_and_was_not_written() {
    let written = Written::with(&[product("a", "price: 1, stock: 40")])
        .then(&[product("a", "price: 2, stock: 40")])
        .then(&[product("a", "price: 2")]);
    assert_eq!(
        written.only_step(),
        ["update shop.a { price: 1 => 2, stock: 40 => unmanaged }"]
    );
}

#[test]
fn a_field_that_is_written_and_whose_value_or_thing_does_not_stay() {
    let with = |stock: i64| [product("a", &format!("stock: {stock}"))];
    let start = || Written::with(&with(40)).then(&with(50));
    let not_managed = [product("a", "")];
    let cases = [
        (
            start().then(&with(40)).then(&not_managed),
            "update shop.a { stock: 40 => unmanaged }",
        ),
        (
            start().then(&not_managed).then(&with(60)),
            "update shop.a { stock: 40 => 60 }",
        ),
        (
            start().then(&not_managed).then(&[]),
            "delete shop.a Product { stock: 40 }",
        ),
    ];
    for (written, operation) in cases {
        assert_eq!(written.only_step(), [operation]);
    }
}
