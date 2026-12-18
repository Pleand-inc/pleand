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
