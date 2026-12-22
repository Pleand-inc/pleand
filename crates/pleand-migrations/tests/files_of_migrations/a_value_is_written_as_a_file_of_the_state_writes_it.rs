use std::env;

use pleand_migrations::{FaultOfTheFolder, Folder};
use pleand_state::FieldOfAThing;
use pleand_syntax::printed;

use crate::folders::{
    fault_of, fault_of_going_through, file_of_the_example, files_after, folder_after,
    folder_of_the_example, history_of, plan_of, replaced, text_of, with_a_sum_that_fits,
};

const VARIABLE: &str = "KEY";

fn planned(folder: &Folder, after: Option<&str>) -> Vec<String> {
    plan_of(folder, after)
        .operations()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_value_of_each_kind() {
    env::set_var(VARIABLE, "hidden");
    let part = "shop.part cafe24::Product { code: \"\\\"quoted\\\" \\{braces\\} back\\\\slash\\nnext\tline 상의\", price: -4, category: shop.tops, display: true, selling: false, key: secret(\"KEY\") }";

    let files = files_after(
        &Folder::default(),
        "first",
        &["shop.tops cafe24::Category { }", part],
    );

    let making = part.replace("shop.part cafe24::", "create shop.part ");
    assert!(files[0].text.lines().any(|line| line == making));
    assert!(files.iter().all(|file| !file.text.contains("hidden")));
}

#[test]
fn a_sale_state_that_is_written_and_read_back() {
    let made = r#"shop.shirt cafe24::Product { code: "SHIRT", display: true, selling: false }"#;
    let changed = r#"shop.shirt cafe24::Product { code: "SHIRT", selling: true }"#;

    let folder = folder_after(&[("first", &[made]), ("second", &[changed])]);

    let making = r#"create shop.shirt Product { code: "SHIRT", display: true, selling: false }"#;
    let change = "update shop.shirt { display: true => unmanaged, selling: false => true }";
    for (migration, operation) in folder.migrations.iter().zip([making, change]) {
        let text = text_of(Some(&migration.bytes));
        assert_eq!(text.lines().last(), Some(operation));
    }
    let snapshot = text_of(folder.snapshot.as_ref());
    assert_eq!(snapshot.lines().last(), Some(changed));
    assert_eq!(
        planned(&folder_after(&[("first", &[made])]), None),
        [making]
    );
    assert_eq!(planned(&folder, Some("0001_first")), [change]);
    let things = history_of(&folder).things_after_the_last();
    assert_eq!(
        things[0].fields,
        [
            ("code".to_owned(), FieldOfAThing::Text("SHIRT".to_owned())),
            ("selling".to_owned(), FieldOfAThing::Bool(true)),
        ]
    );
}

#[test]
fn a_product_that_writes_neither_display_nor_selling() {
    let folder = folder_of_the_example();
    let first = text_of(Some(&folder.migrations[0].bytes));
    let making = r#"create shop.shirt Product { code: "SHIRT", name: "기본 셔츠", price: 12000, category: shop.tops }"#;
    assert!(first.lines().any(|line| line == making));
    for (name, bytes) in [
        ("0001_first.migration", Some(&folder.migrations[0].bytes)),
        ("0002_tees.migration", Some(&folder.migrations[1].bytes)),
        ("snapshot", folder.snapshot.as_ref()),
        ("sum", folder.sum.as_ref()),
    ] {
        assert_eq!(text_of(bytes), file_of_the_example(name));
    }
}

fn printed_in(folder: &Folder, fault: &FaultOfTheFolder) -> String {
    printed(fault, &fault.file, folder.bytes_of(&fault.file))
}

#[test]
fn a_word_that_is_neither_true_nor_false() {
    let written = folder_after(&[("first", &["shop.shirt cafe24::Product { selling: true }"])]);
    for (word, message, columns_after_the_word, mark) in [
        (
            "True",
            "such a name starts with a lower-case letter or `_`",
            0,
            "^^^^",
        ),
        ("yes", "expected an address, such as `shop.tops`", 4, "^"),
    ] {
        let told = |file: &str, line_number: usize, line: &str| {
            let before = line.find(word).unwrap() + columns_after_the_word;
            let (column, space) = (before + 1, " ".repeat(before));
            format!("error: {message}\n --> {file}:{line_number}:{column}\n{line}\n{space}{mark}\n")
        };

        let snapshot = replaced(written.snapshot.as_ref().unwrap(), "true", word);
        let with_a_snapshot = with_a_sum_that_fits(Folder {
            snapshot: Some(snapshot),
            ..written.clone()
        });
        assert_eq!(
            printed_in(&with_a_snapshot, &fault_of(&with_a_snapshot)),
            told(
                "snapshot",
                3,
                &format!("shop.shirt cafe24::Product {{ selling: {word} }}")
            )
        );

        let mut with_a_migration = written.clone();
        with_a_migration.migrations[0].bytes = replaced(&written.migrations[0].bytes, "true", word);
        let with_a_migration = with_a_sum_that_fits(with_a_migration);
        assert_eq!(
            printed_in(
                &with_a_migration,
                &fault_of_going_through(&with_a_migration)
            ),
            told(
                "0001_first.migration",
                4,
                &format!("create shop.shirt Product {{ selling: {word} }}")
            )
        );
    }
}
