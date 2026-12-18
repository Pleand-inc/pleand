use pleand_migrations::{Open, WhyRefused};

use crate::differences::{difference, open, operations, renamed};
use crate::helpers::rename;

const SHIRT: &str = r#"shop.a cafe24::Product { code: "S", price: 1 }"#;

#[test]
fn a_rename_with_another_price() {
    let after = r#"shop.b cafe24::Product { code: "S", price: 2 }"#;
    assert_eq!(
        operations(
            &difference(&[SHIRT], &[after]),
            &renamed(&[("shop.a", "shop.b")])
        ),
        ["rename shop.a => shop.b", "update shop.b { price: 1 => 2 }"]
    );
}

#[test]
fn a_rename_that_is_named_beside_an_equal_thing() {
    let after = [
        r#"shop.c cafe24::Product { code: "S", price: 1 }"#,
        r#"shop.b cafe24::Product { code: "S", price: 2 }"#,
    ];
    assert_eq!(
        operations(
            &difference(&[SHIRT], &after),
            &renamed(&[("shop.a", "shop.b")])
        ),
        [
            "rename shop.a => shop.b",
            r#"create shop.c Product { code: "S", price: 1 }"#,
            "update shop.b { price: 1 => 2 }",
        ]
    );
    let gone = [SHIRT, r#"shop.old cafe24::Product { code: "S", price: 2 }"#];
    let new = [
        r#"shop.b cafe24::Product { code: "S", price: 2 }"#,
        r#"shop.c cafe24::Product { code: "C", price: 2 }"#,
    ];
    let answers = renamed(&[("shop.a", "shop.b"), ("shop.old", "shop.c")]);
    assert_eq!(
        operations(&difference(&gone, &new), &answers),
        [
            "rename shop.a => shop.b",
            "rename shop.old => shop.c",
            "update shop.b { price: 1 => 2 }",
            r#"update shop.c { code: "S" => "C" }"#,
        ]
    );
}

#[test]
fn pairs_that_cannot_be_a_rename() {
    let category = |name: &str| format!("{name} cafe24::Category {{ name: \"{name}\" }}");
    let before = ["shop.gone", "shop.lost", "shop.kept", "shop.other"].map(category);
    let after = [
        "shop.kept",
        "shop.other",
        "shop.new",
        "shop.more",
        "stock.new",
    ]
    .map(category);
    let product = r#"shop.product cafe24::Product { code: "P" }"#.to_owned();
    let before: Vec<&str> = before.iter().map(String::as_str).collect();
    let after: Vec<&str> = after.iter().chain([&product]).map(String::as_str).collect();
    let difference = difference(&before, &after);
    let cases = [
        (
            vec![("shop.kept", "shop.new")],
            WhyRefused::OldIsStillManaged,
            "`shop.kept` cannot be renamed to `shop.new`: the project still manages `shop.kept`",
        ),
        (
            vec![("shop.none", "shop.new")],
            WhyRefused::OldIsNotHeld,
            "`shop.none` cannot be renamed to `shop.new`: no migration made `shop.none`",
        ),
        (
            vec![("shop.gone", "shop.other")],
            WhyRefused::NewIsHeldAlready,
            "`shop.gone` cannot be renamed to `shop.other`: `shop.other` is there already and is no new address",
        ),
        (
            vec![("shop.gone", "shop.none")],
            WhyRefused::NewIsNotManaged,
            "`shop.gone` cannot be renamed to `shop.none`: the project does not manage `shop.none`",
        ),
        (
            vec![("shop.gone", "stock.new")],
            WhyRefused::OtherBlock,
            "`shop.gone` cannot be renamed to `stock.new`: a thing stays in its block",
        ),
        (
            vec![("shop.gone", "shop.product")],
            WhyRefused::OtherType {
                old: "Category".to_owned(),
                new: "Product".to_owned(),
            },
            "`shop.gone` cannot be renamed to `shop.product`: the first is a `Category` and the second is a `Product`",
        ),
        (
            vec![("shop.gone", "shop.new"), ("shop.gone", "shop.more")],
            WhyRefused::OldTwice,
            "`shop.gone` cannot be renamed to `shop.more`: `shop.gone` is renamed twice",
        ),
        (
            vec![("shop.gone", "shop.new"), ("shop.lost", "shop.new")],
            WhyRefused::NewTwice,
            "`shop.lost` cannot be renamed to `shop.new`: two things are renamed to `shop.new`",
        ),
    ];
    for (pairs, why, message) in cases {
        let Open::Refused(refused) = open(&difference, &renamed(&pairs)) else {
            panic!("{pairs:?} is refused");
        };
        assert_eq!(refused.len(), 1, "{pairs:?}");
        let (from, to) = pairs[pairs.len() - 1];
        assert_eq!(refused[0].rename, rename(from, to));
        assert_eq!(refused[0].why, why);
        assert_eq!(refused[0].to_string(), message);
    }
}
