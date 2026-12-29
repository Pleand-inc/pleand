use pleand_migrations::Answers;
use pleand_project::{next_migration_in, things_in};

use crate::helpers::{each_answer, example, files_of, with, with_another};

#[test]
fn texts_that_the_command_would_not_read() {
    let example = example();
    let beside_others = with(
        &example,
        &[
            ("notes.txt", "@"),
            ("migrations/README.md", "@"),
            ("migrations/old.pleand", "@"),
            ("migrations/old/0001_first.migration", "@"),
            (".cache/copy.pleand", "@"),
        ],
    );
    let answers = each_answer(&example);
    assert!(answers.plan.is_ok(), "{answers:?}");
    assert_eq!(each_answer(&beside_others), answers);
}

#[test]
fn a_folder_migrations_that_is_not_at_the_top() {
    let texts = with(&example(), &[("catalog/migrations/sale.pleand", "@")]);
    assert_eq!(
        files_of(&things_in(&texts).unwrap_err()),
        ["catalog/migrations/sale.pleand"]
    );
}

#[test]
fn the_files_of_migrations_that_the_command_reads() {
    let example = example();
    let mut without_the_sum = example.clone();
    without_the_sum.remove("migrations/sum");
    let cases = [
        (
            "migrations/0001_first.migration",
            with_another(
                &example,
                "migrations/0001_first.migration",
                ("12000", "12001"),
            ),
        ),
        (
            "migrations/snapshot",
            with_another(&example, "migrations/snapshot", ("13000", "13001")),
        ),
        ("migrations/sum", without_the_sum),
    ];
    for (file, texts) in cases {
        let faults = next_migration_in(&texts, None, &Answers::default()).unwrap_err();
        assert_eq!(files_of(&faults), [file]);
    }
}
