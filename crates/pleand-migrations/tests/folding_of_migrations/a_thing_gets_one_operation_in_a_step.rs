use crate::histories::{product, Written};

#[test]
fn a_thing_that_is_made_and_then_changed_renamed_or_deleted() {
    let made = [
        product("a", "price: 1"),
        product("b", "price: 2"),
        product("c", "price: 3"),
    ];
    let then = [product("a", "price: 4"), product("d", "price: 2")];
    let written = Written::with(&[])
        .then(&made)
        .then_renamed(&[("shop.b", "shop.d")], &then);
    assert_eq!(
        written.only_step(),
        [
            "create shop.a Product { price: 4 }",
            "create shop.d Product { price: 2 }"
        ]
    );
}

#[test]
fn a_thing_that_was_there_and_is_changed_more_than_once() {
    let written = Written::with(&[product("a", "price: 1")])
        .then(&[product("a", "price: 2")])
        .then(&[product("a", "price: 3")])
        .then(&[product("a", "price: 3, stock: 40")]);
    assert_eq!(
        written.only_step(),
        ["update shop.a { price: 1 => 3, stock: unmanaged => 40 }"]
    );
}

#[test]
fn a_change_that_is_taken_back() {
    let start = || {
        Written::with(&[product("a", "price: 1, stock: 40")])
            .then(&[product("a", "price: 2, stock: 40")])
    };
    let back = start().then(&[product("a", "price: 1, stock: 40")]);
    assert_eq!(back.only_step(), [""; 0]);
    let with_another_stock = start().then(&[product("a", "price: 1, stock: 41")]);
    assert_eq!(
        with_another_stock.only_step(),
        ["update shop.a { stock: 40 => 41 }"]
    );
}

#[test]
fn a_thing_that_was_there_and_is_changed_and_then_deleted() {
    let written = Written::with(&[product("a", "price: 1")])
        .then(&[product("a", "price: 2, stock: 4")])
        .then(&[]);
    assert_eq!(written.only_step(), ["delete shop.a Product { price: 1 }"]);
}

#[test]
fn a_sale_that_is_stopped_and_opened_again() {
    for (while_stopped, once_open, step) in [
        ("selling: false", "selling: true", &[][..]),
        (
            "selling: false, display: false",
            "selling: true, display: false",
            &["update shop.a { display: unmanaged => false }"],
        ),
    ] {
        let written = Written::with(&[product("a", "selling: true")])
            .then(&[product("a", while_stopped)])
            .then(&[product("a", once_open)]);
        assert_eq!(written.only_step(), step);
    }
}
