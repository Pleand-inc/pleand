use pleand_migrations::Answers;

use crate::differences::{difference, operations};

#[test]
fn a_field_that_is_changed_one_that_starts_to_be_managed_and_one_that_stops() {
    let tops = r#"shop.tops cafe24::Category { name: "A" }"#;
    let before = r#"shop.shirt cafe24::Product { code: "S", price: 12000, category: shop.tops }"#;
    let after = r#"shop.shirt cafe24::Product { stock: 40, price: 13000, code: "S" }"#;
    assert_eq!(
        operations(
            &difference(&[tops, before], &[tops, after]),
            &Answers::default()
        ),
        ["update shop.shirt { price: 12000 => 13000, category: shop.tops => unmanaged, stock: unmanaged => 40 }"]
    );
}

#[test]
fn a_sale_state_that_is_changed_one_that_starts_to_be_managed_and_one_that_stops() {
    let before = [
        r#"shop.a cafe24::Product { code: "A", selling: true }"#,
        r#"shop.b cafe24::Product { code: "B" }"#,
        r#"shop.c cafe24::Product { code: "C", selling: false }"#,
        r#"shop.d cafe24::Product { code: "D", selling: false }"#,
        r#"shop.e cafe24::Product { code: "E", display: true }"#,
    ];
    let after = [
        r#"shop.a cafe24::Product { code: "A", selling: false }"#,
        r#"shop.b cafe24::Product { code: "B", selling: false }"#,
        r#"shop.c cafe24::Product { code: "C" }"#,
        r#"shop.d cafe24::Product { code: "D", selling: true }"#,
        r#"shop.e cafe24::Product { code: "E", display: false }"#,
    ];
    assert_eq!(
        operations(&difference(&before, &after), &Answers::default()),
        [
            "update shop.a { selling: true => false }",
            "update shop.b { selling: unmanaged => false }",
            "update shop.c { selling: false => unmanaged }",
            "update shop.d { selling: false => true }",
            "update shop.e { display: true => false }",
        ]
    );
}
