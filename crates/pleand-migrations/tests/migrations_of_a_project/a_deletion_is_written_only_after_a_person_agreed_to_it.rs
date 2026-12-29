use pleand_migrations::{Answers, Open, Questions};

use crate::differences::{difference, open, operations};
use crate::helpers::{address, agreed};

const GONE: &str = r#"shop.gone cafe24::Product { code: "S" }"#;
const NEW: &str = r#"shop.new cafe24::Product { code: "S" }"#;

fn deletion_of(written: &str) -> Open {
    Open::Questions(Questions {
        renames: Vec::new(),
        deletions: vec![address(written)],
    })
}

#[test]
fn a_deletion_without_an_agreement() {
    assert_eq!(
        open(&difference(&[GONE], &[]), &Answers::default()),
        deletion_of("shop.gone")
    );
}

#[test]
fn no_rename_without_an_agreement_to_the_deletion() {
    let no_rename = Answers {
        no_other_rename: true,
        ..Answers::default()
    };
    assert_eq!(
        open(&difference(&[GONE], &[NEW]), &no_rename),
        deletion_of("shop.gone")
    );
}

#[test]
fn one_agreement_to_two_deletions() {
    let other = r#"shop.other cafe24::Product { code: "O" }"#;
    assert_eq!(
        operations(&difference(&[other, GONE], &[]), &agreed()),
        [
            r#"delete shop.gone Product { code: "S" }"#,
            r#"delete shop.other Product { code: "O" }"#,
        ]
    );
}
