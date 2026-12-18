use pleand_migrations::{Difference, Folder, History, Migration};

use crate::folders::{files_after, folder_after, folder_with, history_of};
use crate::helpers::providers;

const ONE: &[&str] = &[r#"shop.a cafe24::Category { name: "A" }"#];
const TWO: &[&str] = &[
    r#"shop.a cafe24::Category { name: "A" }"#,
    r#"shop.b cafe24::Category { name: "B" }"#,
];

fn with_an_empty_migration(history: &History, folder: &Folder, name: &str) -> Folder {
    let things = history.things_after_the_last();
    let difference = Difference::between(things.clone(), things, &providers()).unwrap();
    let migration = Migration {
        name: name.to_owned(),
        operations: Vec::new(),
    };
    folder_with(folder, history.files_with(&migration, &difference))
}

#[test]
fn the_first_the_second_and_one_after_9999() {
    let [first, _, _] = files_after(&Folder::default(), "tees", ONE);
    assert_eq!(first.name, "0001_tees.migration");
    let folder = folder_after(&[("first", ONE)]);
    let [second, _, _] = files_after(&folder, "tees", TWO);
    assert_eq!(second.name, "0002_tees.migration");
    let last = with_an_empty_migration(&history_of(&folder), &folder, "9999_last");
    let [after_the_last, _, _] = files_after(&last, "tees", TWO);
    assert_eq!(after_the_last.name, "10000_tees.migration");
    assert!(after_the_last
        .text
        .starts_with("migration 10000_tees\nafter 9999_last\n\n"));
    let files = files_after(&last, "tees", TWO);
    let past_9999 = folder_with(&last, files);
    assert_eq!(past_9999.migrations.len(), 3);
    assert_eq!(
        history_of(&past_9999).name_of_the_next("more"),
        "10001_more"
    );
}
