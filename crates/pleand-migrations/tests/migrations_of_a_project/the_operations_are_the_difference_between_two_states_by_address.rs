use pleand_migrations::Answers;

use crate::differences::{difference, operations};
use crate::helpers::agreed;

const TOPS: &str = r#"shop.tops cafe24::Category { name: "A" }"#;

#[test]
fn the_first_migration() {
    let shirt = r#"shop.shirt cafe24::Product { code: "S", price: 1, category: shop.tops }"#;
    assert_eq!(
        operations(&difference(&[], &[TOPS, shirt]), &Answers::default()),
        [
            r#"create shop.tops Category { name: "A" }"#,
            r#"create shop.shirt Product { code: "S", price: 1, category: shop.tops }"#,
        ]
    );
}

#[test]
fn a_change_a_thing_that_is_new_and_a_thing_that_is_gone() {
    let before = [
        r#"shop.a cafe24::Product { code: "A", price: 1 }"#,
        r#"shop.b cafe24::Product { code: "B", price: 1 }"#,
        r#"shop.c cafe24::Product { code: "C", price: 1 }"#,
    ];
    let after = [
        r#"shop.a cafe24::Product { code: "A", price: 2 }"#,
        r#"shop.b cafe24::Product { code: "B", price: 1 }"#,
        r#"shop.d cafe24::Product { code: "D", price: 1 }"#,
    ];
    let difference = difference(&before, &after);
    assert!(!difference.is_empty());
    assert_eq!(
        operations(&difference, &agreed()),
        [
            r#"create shop.d Product { code: "D", price: 1 }"#,
            "update shop.a { price: 1 => 2 }",
            r#"delete shop.c Product { code: "C", price: 1 }"#,
        ]
    );
}

#[test]
fn the_same_things_in_another_order() {
    let other = r#"shop.other cafe24::Category { name: "B", place: 4 }"#;
    let other_in_another_order = r#"shop.other cafe24::Category { place: 4, name: "B" }"#;
    let difference = difference(&[TOPS, other], &[other_in_another_order, TOPS]);
    assert!(difference.is_empty());
    assert_eq!(operations(&difference, &Answers::default()).len(), 0);
}
