use crate::histories::{category, product, Written};

#[test]
fn a_thing_that_is_renamed_twice() {
    let shirt =
        |price: i64, of: &str| product("shirt", &format!("price: {price}, category: shop.{of}"));
    let written = Written::with(&[category("a", ""), shirt(1, "a")])
        .then_renamed(&[("shop.a", "shop.b")], &[category("b", ""), shirt(1, "b")])
        .then_renamed(&[("shop.b", "shop.c")], &[category("c", ""), shirt(1, "c")])
        .then(&[category("c", ""), shirt(2, "c")]);
    assert_eq!(
        written.only_step(),
        [
            "rename shop.a => shop.c",
            "update shop.shirt { price: 1 => 2 }"
        ]
    );
}

#[test]
fn two_things_that_change_their_names() {
    let named = |one: &str, other: &str| [product(one, "price: 1"), product(other, "price: 2")];
    let written = Written::with(&named("a", "b"))
        .then_renamed(&[("shop.a", "shop.t")], &named("t", "b"))
        .then_renamed(&[("shop.b", "shop.a")], &named("t", "a"))
        .then_renamed(&[("shop.t", "shop.b")], &named("b", "a"));
    assert_eq!(
        written.only_step(),
        ["rename shop.a => shop.b", "rename shop.b => shop.a"]
    );
}

#[test]
fn a_renamed_thing_that_is_changed_and_a_new_thing_that_refers_to_it() {
    let written = Written::with(&[category("b", "name: \"B\"")])
        .then(&[category("b", "name: \"C\"")])
        .then_renamed(
            &[("shop.b", "shop.a")],
            &[
                category("a", "name: \"C\""),
                product("shirt", "category: shop.a"),
            ],
        );
    assert_eq!(
        written.only_step(),
        [
            "rename shop.b => shop.a",
            "create shop.shirt Product { category: shop.a }",
            "update shop.a { name: \"B\" => \"C\" }"
        ]
    );
}

#[test]
fn a_thing_that_is_renamed_and_then_deleted() {
    let written = Written::with(&[product("a", "price: 1")])
        .then_renamed(&[("shop.a", "shop.b")], &[product("b", "price: 1")])
        .then(&[]);
    assert_eq!(written.only_step(), ["delete shop.a Product { price: 1 }"]);
}

#[test]
fn a_thing_that_leaves_a_category_that_is_renamed_and_then_deleted() {
    let written = Written::with(&[
        category("a", ""),
        category("new", "name: \"N\""),
        product("shirt", "category: shop.a"),
    ])
    .then_renamed(
        &[("shop.a", "shop.b")],
        &[
            category("b", ""),
            category("new", "name: \"N\""),
            product("shirt", "category: shop.b"),
        ],
    )
    .then(&[
        category("new", "name: \"N\""),
        product("shirt", "category: shop.new"),
    ]);
    assert_eq!(
        written.only_step(),
        [
            "update shop.shirt { category: shop.a => shop.new }",
            "delete shop.a Category { }"
        ]
    );
}

#[test]
fn a_new_thing_at_an_address_that_was_left() {
    let written = Written::with(&[product("a", "price: 1")])
        .then_renamed(&[("shop.a", "shop.b")], &[product("b", "price: 1")])
        .then(&[product("b", "price: 1"), category("a", "")]);
    assert_eq!(
        written.only_step(),
        ["rename shop.a => shop.b", "create shop.a Category { }"]
    );
}
