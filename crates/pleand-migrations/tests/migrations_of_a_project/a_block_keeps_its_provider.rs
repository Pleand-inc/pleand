use pleand_migrations::{Answers, Difference, FaultOfTheState};

use crate::differences::{difference, operations};
use crate::helpers::{providers, things};

const ITEM: &str = r#"shop.a naver::Item { name: "A" }"#;

#[test]
fn things_of_another_provider_in_a_block() {
    let before = things(&[
        r#"shop.a cafe24::Category { name: "A" }"#,
        r#"shop.b cafe24::Category { name: "B" }"#,
    ]);
    let after = things(&[ITEM, r#"shop.c naver::Item { name: "C" }"#]);
    let faults = Difference::between(before, after, &providers())
        .err()
        .unwrap();
    assert_eq!(
        faults,
        [FaultOfTheState::OtherProvider {
            target: "shop".to_owned(),
            before: "cafe24".to_owned(),
            after: "naver".to_owned(),
        }]
    );
    assert_eq!(
        faults[0].to_string(),
        "the things of `shop` are of `cafe24` in the migrations and of `naver` now, and things of another provider get a block of another name"
    );
}

#[test]
fn a_block_that_was_empty() {
    let other = r#"more.a cafe24::Category { name: "A" }"#;
    assert_eq!(
        operations(&difference(&[other], &[other, ITEM]), &Answers::default()),
        [r#"create shop.a Item { name: "A" }"#]
    );
}
