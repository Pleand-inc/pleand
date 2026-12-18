use crate::helpers::{checked, folder_of_the_test, run, write, PROJECT};

const DEEPEST_LEVEL: usize = 256;

#[test]
fn a_file_nested_256_levels_deep() {
    let folder = folder_of_the_test("a_file_nested_256_levels_deep");
    let nested = format!(
        "let a = {}1{}\n",
        "(".repeat(DEEPEST_LEVEL),
        ")".repeat(DEEPEST_LEVEL)
    );
    write(
        &folder,
        &[("project.pleand", PROJECT), ("main.pleand", &nested)],
    );
    assert_eq!(
        run(&folder, &["check"]),
        checked("2 files, which manage 0 things")
    );
}
