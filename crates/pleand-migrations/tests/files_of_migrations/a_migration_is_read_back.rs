use pleand_migrations::{Difference, Folder, Migration, Operation};

use crate::fields::with_the_fields_in_order;
use crate::folders::{folder_after, folder_with, history_of, plan_of};
use crate::helpers::{agreed, providers, rename, things};

const BEFORE: [&str; 4] = [
    r#"shop.old cafe24::Category { name: "O" }"#,
    r#"shop.a cafe24::Category { name: "\"a\" \{b\} \\c\nd", parent: shop.old, key: secret("K"), place: 1 }"#,
    r#"shop.c cafe24::Category { name: "C", place: 3 }"#,
    r#"shop.gone cafe24::Category { name: "G" }"#,
];

const AFTER: [&str; 5] = [
    r#"shop.new cafe24::Category { name: "O" }"#,
    r#"shop.b cafe24::Category { name: "", parent: shop.new, key: secret("M"), place: -9223372036854775808 }"#,
    r#"shop.a cafe24::Category { name: "=> unmanaged", parent: shop.b, key: secret("L"), place: -2 }"#,
    r#"shop.c cafe24::Category { name: "C", parent: shop.new }"#,
    "shop.d cafe24::Category { }",
];

fn written() -> (Folder, Vec<Operation>) {
    let folder = folder_after(&[("first", &BEFORE)]);
    let history = history_of(&folder);
    let difference = Difference::between(
        history.things_after_the_last(),
        things(&AFTER),
        &providers(),
    )
    .unwrap();
    let mut answers = agreed();
    answers.renames.push(rename("shop.old", "shop.new"));
    let migration = Migration {
        name: history.name_of_the_next("each_kind"),
        operations: difference.operations(&answers).unwrap(),
    };
    let files = history.files_with(&migration, &difference);
    (folder_with(&folder, files), migration.operations)
}

#[test]
fn each_kind_of_operation_is_read_back() {
    let (folder, operations) = written();
    let lines: Vec<String> = operations.iter().map(ToString::to_string).collect();
    let words: Vec<&str> = lines
        .iter()
        .map(|line| line.split_once(" shop.").unwrap().0)
        .collect();
    assert_eq!(
        words,
        ["rename", "create", "create", "update", "update", "delete"]
    );
    assert!(lines[4].contains("parent: unmanaged => shop.new, place: 3 => unmanaged"));
    let plan = plan_of(&folder, Some("0001_first"));
    assert_eq!(plan.migrations, ["0002_each_kind"]);
    assert_eq!(plan.operations_one_by_one, 6);
    assert_eq!(plan.steps.len(), 1);
    let planned: Vec<Operation> = plan.operations().map(with_the_fields_in_order).collect();
    let written: Vec<Operation> = operations.iter().map(with_the_fields_in_order).collect();
    assert_eq!(planned, written);
}

#[test]
fn a_migration_that_git_wrote_on_windows() {
    let (mut folder, _) = written();
    let plan = plan_of(&folder, None);
    for file in &mut folder.migrations {
        assert!(file.bytes.ends_with(b"\n"));
        let text = String::from_utf8(file.bytes.clone()).unwrap();
        file.bytes = text.replace('\n', "\r\n").into_bytes();
    }
    assert_eq!(plan_of(&folder, None), plan);
}
