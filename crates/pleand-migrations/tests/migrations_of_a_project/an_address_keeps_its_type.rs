use pleand_migrations::{Answers, Difference, FaultOfTheState};

use crate::differences::{difference, operations};
use crate::helpers::{address, providers, things};

const CATEGORY: &str = r#"shop.sale cafe24::Category { name: "A" }"#;

#[test]
fn a_category_at_the_address_of_a_product() {
    let before = things(&[r#"shop.sale cafe24::Product { code: "S" }"#]);
    let after = things(&[CATEGORY, r#"shop.new cafe24::Category { name: "B" }"#]);
    let faults = Difference::between(before, after, &providers())
        .err()
        .unwrap();
    assert_eq!(
        faults,
        [FaultOfTheState::OtherType {
            address: address("shop.sale"),
            before: "Product".to_owned(),
            after: "Category".to_owned(),
        }]
    );
    assert_eq!(
        faults[0].to_string(),
        "`shop.sale` is a `Product` in the migrations and a `Category` now, and a thing of another type gets another name"
    );
}

#[test]
fn an_address_that_the_snapshot_does_not_hold() {
    assert_eq!(
        operations(&difference(&[], &[CATEGORY]), &Answers::default()),
        [r#"create shop.sale Category { name: "A" }"#]
    );
}
