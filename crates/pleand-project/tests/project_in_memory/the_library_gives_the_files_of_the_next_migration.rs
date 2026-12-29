use pleand_migrations::{Answers, NewFile, Operation};
use pleand_project::NextMigration;

use crate::helpers::{
    changed_after_the_first_migration, example, example_before_its_second_migration,
    example_with_the_price, next, plan, rename, with_the_files_of, written,
};

fn shown(operations: &[Operation]) -> Vec<String> {
    operations.iter().map(ToString::to_string).collect()
}

#[test]
fn the_migrations_of_the_example_project() {
    let texts = example_before_its_second_migration();
    let as_they_were = texts.clone();
    let example = example();
    let migration = written(&texts, "tees", &Answers::default());
    assert_eq!(migration.migration.name, "0002_tees");
    assert_eq!(
        migration.files,
        [
            "migrations/0002_tees.migration",
            "migrations/snapshot",
            "migrations/sum",
        ]
        .map(|path| NewFile {
            name: path.to_owned(),
            text: String::from_utf8(example[path].clone()).unwrap(),
        })
    );
    assert_eq!(texts, as_they_were);
}

#[test]
fn the_files_put_beside_the_texts() {
    let before = example_with_the_price("14000");
    let migration = written(&before, "price", &Answers::default());
    let after = with_the_files_of(&before, &migration);
    assert_eq!(
        next(&after, Some("again"), &Answers::default()),
        NextMigration::NothingDiffers
    );
    let plan = plan(&after, Some("0002_tees"));
    assert_eq!(plan.migrations, ["0003_price"]);
    let operations: Vec<Operation> = plan.operations().cloned().collect();
    assert_eq!(operations, migration.migration.operations);
    assert_eq!(
        shown(&operations),
        ["update shop.shirt { price: 13000 => 14000 }"]
    );
}

#[test]
fn a_rename_and_a_deletion_that_are_answered() {
    let texts =
        changed_after_the_first_migration(&[("tops", "A"), ("shirt", "S")], &[("top_wear", "A")]);
    let answers = Answers {
        renames: vec![rename("shop.tops", "shop.top_wear")],
        deletions: true,
        ..Answers::default()
    };
    assert_eq!(
        shown(&written(&texts, "wear", &answers).migration.operations),
        [
            "rename shop.tops => shop.top_wear",
            "delete shop.shirt Category { name: \"S\" }",
        ]
    );
}

#[test]
fn one_rename_and_no_other() {
    let texts = changed_after_the_first_migration(
        &[("tops", "A"), ("old", "B")],
        &[("top_wear", "A"), ("new", "B")],
    );
    let answers = Answers {
        renames: vec![rename("shop.tops", "shop.top_wear")],
        no_other_rename: true,
        deletions: true,
    };
    assert_eq!(
        shown(&written(&texts, "wear", &answers).migration.operations),
        [
            "rename shop.tops => shop.top_wear",
            "create shop.new Category { name: \"B\" }",
            "delete shop.old Category { name: \"B\" }",
        ]
    );
}
