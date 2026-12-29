use pleand_migrations::{Answers, Questions, RefusedRename, WhyRefused};
use pleand_project::{address_of, next_migration_in, MissingAnswers, NextMigration};

use crate::helpers::{
    changed_after_the_first_migration, example, example_with_the_price, next, places_of, rename,
    with_another,
};

const TOPS_AND_SHIRT: [(&str, &str); 2] = [("tops", "A"), ("shirt", "S")];

fn numbered(start: &str) -> Vec<(String, String)> {
    (0..12)
        .map(|number| (format!("{start}{number:02}"), format!("{number:02}")))
        .collect()
}

fn borrowed(entries: &[(String, String)]) -> Vec<(&str, &str)> {
    entries
        .iter()
        .map(|(entry, name)| (entry.as_str(), name.as_str()))
        .collect()
}

#[test]
fn nothing_differs() {
    for name in [Some("again"), None] {
        assert_eq!(
            next(&example(), name, &Answers::default()),
            NextMigration::NothingDiffers
        );
    }
}

#[test]
fn all_answers_are_missing() {
    let texts = changed_after_the_first_migration(&TOPS_AND_SHIRT, &[("top_wear", "A")]);
    assert_eq!(
        next(&texts, None, &Answers::default()),
        NextMigration::AnswersMissing(MissingAnswers {
            needs_a_name: true,
            questions: Questions {
                renames: vec![rename("shop.tops", "shop.top_wear")],
                deletions: vec![address_of("shop.shirt").unwrap()],
            },
        })
    );
}

#[test]
fn the_name_alone_is_missing() {
    assert_eq!(
        next(&example_with_the_price("14000"), None, &Answers::default()),
        NextMigration::AnswersMissing(MissingAnswers {
            needs_a_name: true,
            questions: Questions::default(),
        })
    );
}

#[test]
fn twelve_deletions() {
    let gone = numbered("a");
    let texts = changed_after_the_first_migration(&borrowed(&gone), &[]);
    let deletions = gone
        .iter()
        .map(|(entry, _)| address_of(&format!("shop.{entry}")).unwrap());
    assert_eq!(
        next(&texts, Some("less"), &Answers::default()),
        NextMigration::AnswersMissing(MissingAnswers {
            needs_a_name: false,
            questions: Questions {
                renames: Vec::new(),
                deletions: deletions.collect(),
            },
        })
    );
}

#[test]
fn twelve_pairs_that_may_be_a_rename() {
    let texts =
        changed_after_the_first_migration(&borrowed(&numbered("a")), &borrowed(&numbered("b")));
    let pairs =
        (0..12).map(|number| rename(&format!("shop.a{number:02}"), &format!("shop.b{number:02}")));
    assert_eq!(
        next(&texts, Some("more"), &Answers::default()),
        NextMigration::AnswersMissing(MissingAnswers {
            needs_a_name: false,
            questions: Questions {
                renames: pairs.collect(),
                deletions: Vec::new(),
            },
        })
    );
}

#[test]
fn a_rename_that_is_refused_beside_missing_answers_and_beside_a_fault() {
    let texts =
        changed_after_the_first_migration(&TOPS_AND_SHIRT, &[("top_wear", "A"), ("shirt", "S")]);
    let answers = Answers {
        renames: vec![rename("shop.shirt", "shop.top_wear")],
        ..Answers::default()
    };
    assert_eq!(
        next(&texts, None, &answers),
        NextMigration::Refused(vec![RefusedRename {
            rename: rename("shop.shirt", "shop.top_wear"),
            why: WhyRefused::OldIsStillManaged,
        }])
    );
    let with_a_fault = with_another(
        &texts,
        "main.pleand",
        ("manage shop {", "let a = missing\nmanage shop {"),
    );
    let faults = next_migration_in(&with_a_fault, None, &answers).unwrap_err();
    assert_eq!(places_of(&faults, &with_a_fault), ["main.pleand:1:9"]);
}
