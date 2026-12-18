use std::path::Path;

use crate::helpers::{checked, folder_of_the_test, run, said, write, PROJECT};

#[test]
fn the_example_project() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(
        run(&repository, &["check", "examples/shop"]),
        said("checked 2 files, which manage 5 things, and 2 migrations")
    );
}

#[test]
fn one_file_and_one_thing_and_two_blocks() {
    let folder = folder_of_the_test("one_file_and_one_thing_and_two_blocks");
    write(&folder, &[("project.pleand", PROJECT)]);
    assert_eq!(
        run(&folder, &["check"]),
        checked("1 file, which manages 0 things")
    );
    let block =
        |target: &str| format!("manage {target} {{ tops: cafe24::Category {{ name: \"A\" }} }}\n");
    let project = r#"environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "m", app: secret("B") }, other: cafe24::Shop { mall: "n", app: secret("B") } }"#;
    write(
        &folder,
        &[("project.pleand", project), ("main.pleand", &block("shop"))],
    );
    run(&folder, &["generate", "--name", "one"]);
    assert_eq!(
        run(&folder, &["check"]),
        said("checked 2 files, which manage 1 thing, and 1 migration")
    );
    let two = format!("{}{}", block("shop"), block("other"));
    write(&folder, &[("main.pleand", &two)]);
    run(&folder, &["generate", "--name", "two"]);
    assert_eq!(
        run(&folder, &["check"]),
        said("checked 2 files, which manage 2 things, and 2 migrations")
    );
}
