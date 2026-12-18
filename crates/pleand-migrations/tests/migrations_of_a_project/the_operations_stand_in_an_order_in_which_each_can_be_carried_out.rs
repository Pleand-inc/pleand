use pleand_migrations::Answers;

use crate::carried_out::assert_that_the_operations_lead_from;
use crate::differences::{difference, operations, renamed};
use crate::helpers::agreed;
use crate::small_states::small_states;

#[test]
fn things_that_refer_to_each_other() {
    let after = [
        r#"shop.shirt cafe24::Product { code: "S", category: shop.tops }"#,
        r#"shop.tops cafe24::Category { name: "T", parent: shop.all }"#,
        r#"shop.other cafe24::Category { name: "O" }"#,
        r#"shop.all cafe24::Category { name: "A" }"#,
    ];
    assert_eq!(
        operations(&difference(&[], &after), &Answers::default()),
        [
            r#"create shop.all Category { name: "A" }"#,
            r#"create shop.tops Category { name: "T", parent: shop.all }"#,
            r#"create shop.shirt Product { code: "S", category: shop.tops }"#,
            r#"create shop.other Category { name: "O" }"#,
        ]
    );
}

#[test]
fn a_category_that_is_replaced() {
    let before = [
        r#"shop.old cafe24::Category { name: "O" }"#,
        r#"shop.part cafe24::Category { name: "P", parent: shop.old }"#,
        r#"shop.shirt cafe24::Product { code: "S", category: shop.part }"#,
    ];
    let after = [
        r#"shop.shirt cafe24::Product { code: "S", category: shop.new }"#,
        r#"shop.new cafe24::Category { name: "N" }"#,
    ];
    assert_eq!(
        operations(&difference(&before, &after), &agreed()),
        [
            r#"create shop.new Category { name: "N" }"#,
            "update shop.shirt { category: shop.part => shop.new }",
            r#"delete shop.part Category { name: "P", parent: shop.old }"#,
            r#"delete shop.old Category { name: "O" }"#,
        ]
    );
}

#[test]
fn two_categories_that_change_places() {
    let before = [
        r#"shop.all cafe24::Category { name: "A" }"#,
        r#"shop.part cafe24::Category { name: "P", parent: shop.all }"#,
        r#"shop.tops cafe24::Category { name: "T", parent: shop.part }"#,
    ];
    let after = [
        r#"shop.all cafe24::Category { name: "A" }"#,
        r#"shop.part cafe24::Category { name: "P", parent: shop.tops }"#,
        r#"shop.tops cafe24::Category { name: "T", parent: shop.all }"#,
    ];
    assert_eq!(
        operations(&difference(&before, &after), &Answers::default()),
        [
            "update shop.tops { parent: shop.part => shop.all }",
            "update shop.part { parent: shop.all => shop.tops }",
        ]
    );
}

#[test]
fn renames_and_deletions_that_are_free_of_each_other() {
    let before = [
        r#"shop.y cafe24::Category { name: "Y" }"#,
        r#"shop.x cafe24::Category { name: "X" }"#,
        r#"shop.d cafe24::Category { name: "D" }"#,
        r#"shop.c cafe24::Category { name: "C" }"#,
        r#"shop.kept cafe24::Category { name: "K" }"#,
    ];
    let after = [
        r#"shop.kept cafe24::Category { name: "L" }"#,
        r#"shop.a cafe24::Category { name: "Y" }"#,
        r#"shop.b cafe24::Category { name: "X" }"#,
        r#"shop.n cafe24::Category { name: "N" }"#,
    ];
    let answers = Answers {
        deletions: true,
        ..renamed(&[("shop.y", "shop.a"), ("shop.x", "shop.b")])
    };
    assert_eq!(
        operations(&difference(&before, &after), &answers),
        [
            "rename shop.x => shop.b",
            "rename shop.y => shop.a",
            r#"create shop.n Category { name: "N" }"#,
            r#"update shop.kept { name: "K" => "L" }"#,
            r#"delete shop.c Category { name: "C" }"#,
            r#"delete shop.d Category { name: "D" }"#,
        ]
    );
}

#[test]
fn every_pair_of_small_states() {
    let states = small_states();
    assert_eq!(states.len(), 121);
    let runs: usize = states
        .iter()
        .flat_map(|before| states.iter().map(move |after| (before, after)))
        .map(|(before, after)| assert_that_the_operations_lead_from(before, after))
        .sum();
    assert_eq!(runs, 121 * 121 + 240);
}
