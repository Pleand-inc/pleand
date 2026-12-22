#![cfg(test)]

use pleand_migrations::{Answers, Difference, FaultOfTheState};
use pleand_state::Thing;

use crate::differences::{difference, operations};
use crate::helpers::{providers, things};

const ITEM: &str = r#"shop.a naver::Item { name: "A" }"#;

fn only_fault_between(before: Vec<Thing>, after: Vec<Thing>) -> FaultOfTheState {
    let faults = Difference::between(before, after, &providers())
        .err()
        .unwrap();
    let [fault] = <[FaultOfTheState; 1]>::try_from(faults).unwrap();
    fault
}

fn naver_in_a_block_of_cafe24() -> FaultOfTheState {
    FaultOfTheState::OtherProvider {
        target: "shop".to_owned(),
        before: "cafe24".to_owned(),
        after: "naver".to_owned(),
    }
}

#[test]
fn things_of_another_provider_in_a_block() {
    let before = things(&[
        r#"shop.a cafe24::Category { name: "A" }"#,
        r#"shop.b cafe24::Category { name: "B" }"#,
    ]);
    let after = things(&[ITEM, r#"shop.c naver::Item { name: "C" }"#]);
    let fault = only_fault_between(before, after);
    assert_eq!(fault, naver_in_a_block_of_cafe24());
    assert_eq!(
        fault.to_string(),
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

#[test]
fn products_of_another_provider_at_the_addresses_of_the_snapshot() {
    let products_of = |provider: &str| {
        let line = |address: &str, code: &str| {
            format!(
                r#"{address} {provider}::Product {{ code: "{code}", name: "{code}", price: 1 }}"#
            )
        };
        things(&[&line("shop.shirt", "SHIRT"), &line("shop.tee", "TEE")])
    };
    assert_eq!(
        only_fault_between(products_of("cafe24"), products_of("naver")),
        naver_in_a_block_of_cafe24()
    );
}
