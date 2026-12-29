use crate::helpers::{
    checked, fault_of_the_text_in, faults, folder_of_the_test, run, write, FAULT_OF_THE_TEXT,
    MODULE, PROJECT,
};

#[test]
fn files_at_the_top_and_in_a_folder() {
    let folder = folder_of_the_test("files_at_the_top_and_in_a_folder");
    let read = [
        "catalog/migrations/sale.pleand",
        "catalog/tees.pleand",
        "main.pleand",
        "project.pleand",
    ];
    write(
        &folder,
        &[
            (read[3], FAULT_OF_THE_TEXT),
            (read[2], FAULT_OF_THE_TEXT),
            (read[1], FAULT_OF_THE_TEXT),
            (read[0], FAULT_OF_THE_TEXT),
            ("notes.txt", FAULT_OF_THE_TEXT),
        ],
    );
    let err: String = read.iter().map(|file| fault_of_the_text_in(file)).collect();
    assert_eq!(run(&folder, &["check"]), faults(&err));
}

#[cfg(unix)]
#[test]
fn a_file_in_migrations_in_a_hidden_folder_and_behind_a_link() {
    use std::os::unix::fs::symlink;

    let folder = folder_of_the_test("a_file_in_migrations_in_a_hidden_folder_and_behind_a_link");
    write(
        &folder,
        &[
            ("shop/project.pleand", PROJECT),
            ("shop/migrations/old.pleand", FAULT_OF_THE_TEXT),
            ("shop/migrations/old/sale.pleand", FAULT_OF_THE_TEXT),
            ("shop/.cache/copy.pleand", FAULT_OF_THE_TEXT),
            ("elsewhere/other.pleand", FAULT_OF_THE_TEXT),
        ],
    );
    symlink(folder.join("elsewhere"), folder.join("shop/outside")).unwrap();
    symlink(
        folder.join("elsewhere/other.pleand"),
        folder.join("shop/linked.pleand"),
    )
    .unwrap();
    assert_eq!(
        run(&folder, &["check", "shop"]),
        checked("1 file, which manages 0 things")
    );
}

#[test]
fn a_project_that_is_given_by_a_path_with_a_point() {
    let folder = folder_of_the_test("a_project_that_is_given_by_a_path_with_a_point");
    write(
        &folder,
        &[
            ("shop/project.pleand", PROJECT),
            ("shop/main.pleand", MODULE),
            ("beside/notes.txt", MODULE),
        ],
    );
    assert_eq!(
        run(&folder.join("shop"), &["check", "."]),
        checked("2 files, which manage 0 things")
    );
    assert_eq!(
        run(&folder.join("beside"), &["check", "../shop"]),
        checked("2 files, which manage 0 things")
    );
}
