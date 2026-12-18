use crate::families::FAMILIES;
use crate::histories::{category, product, Written};
use crate::short_histories::History;

#[test]
fn a_product_that_gets_a_later_category() {
    let written = Written::with(&[])
        .then(&[product("shirt", "price: 1")])
        .then(&[
            category("tops", ""),
            product("shirt", "price: 1, category: shop.tops"),
        ])
        .then(&[
            category("sale", ""),
            product("shirt", "price: 1, category: shop.sale"),
        ]);
    assert_eq!(
        written.only_step(),
        [
            "create shop.sale Category { }",
            "create shop.shirt Product { price: 1, category: shop.sale }"
        ]
    );
}

#[test]
fn a_category_that_is_replaced_over_three_migrations() {
    let old = [category("old", ""), category("part", "parent: shop.old")];
    let products = |price: i64, of: &str| {
        [
            product("a", &format!("category: shop.{of}")),
            product("b", &format!("price: {price}, category: shop.{of}")),
        ]
    };
    let new = [category("new", "name: \"N\"")];
    let written = Written::with(&[&old[..], &products(1, "part")].concat())
        .then(&[&old[..], &products(2, "part")].concat())
        .then(&[&old[..], &new, &products(2, "new")].concat())
        .then(&[&new[..], &products(2, "new")].concat());
    assert_eq!(
        written.only_step(),
        [
            "create shop.new Category { name: \"N\" }",
            "update shop.b { price: 1 => 2, category: shop.part => shop.new }",
            "update shop.a { category: shop.part => shop.new }",
            "delete shop.part Category { parent: shop.old }",
            "delete shop.old Category { }"
        ]
    );
}

#[test]
fn a_category_that_moves_below_one_that_was_below_it_through_one_that_stays() {
    let middle = category("middle", "parent: shop.low");
    let before = |name: &str| {
        [
            category("top", &format!("name: \"{name}\"")),
            category("low", "parent: shop.top"),
            middle.clone(),
        ]
    };
    let written = Written::with(&before("T")).then(&before("U")).then(&[
        category("top", "name: \"U\", parent: shop.middle"),
        category("low", ""),
        middle.clone(),
    ]);
    assert_eq!(
        written.only_step(),
        [
            "update shop.low { parent: shop.top => unmanaged }",
            "update shop.top { name: \"T\" => \"U\", parent: unmanaged => shop.middle }"
        ]
    );
}

#[test]
fn things_that_are_free_of_each_other() {
    let z = product("z", "price: 1");
    let written = Written::with(&[])
        .then(std::slice::from_ref(&z))
        .then(&[product("a", "price: 1"), z]);
    assert_eq!(
        written.only_step(),
        [
            "create shop.z Product { price: 1 }",
            "create shop.a Product { price: 1 }"
        ]
    );
}

#[test]
fn each_migration_of_the_short_histories_by_itself() {
    for (family, count) in FAMILIES {
        let held =
            family.count_of_the_histories_that(History::assert_that_each_migration_is_a_step);
        assert_eq!(held, count);
    }
}
