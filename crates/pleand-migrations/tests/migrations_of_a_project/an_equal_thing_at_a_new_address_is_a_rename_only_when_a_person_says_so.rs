use pleand_migrations::{Open, Questions};

use crate::differences::{difference, none_renamed, open, operations, renamed};
use crate::helpers::{agreed, rename};

const TOPS: &str = r#"shop.tops cafe24::Category { name: "A" }"#;
const TOP_WEAR: &str = r#"shop.top_wear cafe24::Category { name: "A" }"#;

#[test]
fn a_pair_that_is_renamed_and_one_that_is_not() {
    let before = [
        TOPS,
        r#"shop.shirt cafe24::Product { code: "S", category: shop.tops }"#,
    ];
    let after = [
        TOP_WEAR,
        r#"shop.shirt cafe24::Product { code: "S", category: shop.top_wear }"#,
    ];
    let difference = difference(&before, &after);
    assert_eq!(
        operations(&difference, &renamed(&[("shop.tops", "shop.top_wear")])),
        ["rename shop.tops => shop.top_wear"]
    );
    assert_eq!(
        operations(&difference, &none_renamed()),
        [
            r#"create shop.top_wear Category { name: "A" }"#,
            "update shop.shirt { category: shop.tops => shop.top_wear }",
            r#"delete shop.tops Category { name: "A" }"#,
        ]
    );
}

#[test]
fn two_renames_of_which_one_refers_to_the_other() {
    let before = [
        r#"shop.shirt cafe24::Product { code: "S", category: shop.tops }"#,
        TOPS,
    ];
    let after = [
        r#"shop.basic_shirt cafe24::Product { code: "S", category: shop.top_wear }"#,
        TOP_WEAR,
    ];
    let difference = difference(&before, &after);
    let pairs = [
        ("shop.shirt", "shop.basic_shirt"),
        ("shop.tops", "shop.top_wear"),
    ];
    let questions = |pairs: &[(&str, &str)]| {
        Open::Questions(Questions {
            renames: pairs.iter().map(|(from, to)| rename(from, to)).collect(),
            deletions: Vec::new(),
        })
    };
    assert_eq!(open(&difference, &agreed()), questions(&pairs));
    assert_eq!(
        open(&difference, &renamed(&pairs[1..])),
        questions(&pairs[..1])
    );
    assert_eq!(
        operations(&difference, &renamed(&pairs)),
        [
            "rename shop.shirt => shop.basic_shirt",
            "rename shop.tops => shop.top_wear",
        ]
    );
}

#[test]
fn a_thing_that_is_nearly_equal_an_equal_one_of_another_block_and_one_that_is_equal_to_a_thing_that_stays(
) {
    let kept = r#"shop.kept cafe24::Product { code: "K", price: 1 }"#;
    let gone = r#"shop.gone cafe24::Product { code: "S", price: 1 }"#;
    let changed = r#"shop.kept cafe24::Product { code: "K", price: 2 }"#;
    for new in [
        r#"shop.new cafe24::Product { code: "S", price: 2 }"#,
        r#"shop.new cafe24::Product { code: "S", price: 1, stock: 4 }"#,
        r#"shop.new cafe24::Product { code: "S" }"#,
        r#"more.new cafe24::Product { code: "S", price: 1 }"#,
        r#"shop.new cafe24::Category { code: "S", price: 1 }"#,
        r#"shop.new cafe24::Product { code: "K", price: 1 }"#,
    ] {
        let found = operations(&difference(&[kept, gone], &[changed, new]), &agreed());
        assert_eq!(found.len(), 3, "{new} gave {found:?}");
    }
    let below_a_new_one = [
        r#"shop.new cafe24::Product { code: "S", price: 1, category: shop.other }"#,
        r#"shop.other cafe24::Category { name: "B" }"#,
    ];
    let below_the_old_one = [
        r#"shop.gone cafe24::Product { code: "S", price: 1, category: shop.tops }"#,
        TOPS,
    ];
    assert_eq!(
        operations(&difference(&below_the_old_one, &below_a_new_one), &agreed()).len(),
        4
    );
}
