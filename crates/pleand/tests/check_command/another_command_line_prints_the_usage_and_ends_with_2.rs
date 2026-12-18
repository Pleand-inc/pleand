use crate::helpers::{folder_of_the_test, refused, run, write, PROJECT, USAGE};

#[test]
fn no_command() {
    let folder = folder_of_the_test("no_command");
    assert_eq!(run(&folder, &[]), refused(USAGE));
}

#[test]
fn an_unknown_command() {
    let folder = folder_of_the_test("an_unknown_command");
    assert_eq!(
        run(&folder, &["migrate", "--env", "develop"]),
        refused(&format!(
            "error: `migrate` is no command of this version\n{USAGE}"
        ))
    );
}

#[test]
fn two_folders_and_an_argument_that_starts_with_a_dash() {
    let folder = folder_of_the_test("two_folders_and_an_argument_that_starts_with_a_dash");
    write(
        &folder,
        &[
            ("shop/project.pleand", PROJECT),
            ("other/project.pleand", PROJECT),
        ],
    );
    assert_eq!(run(&folder, &["check", "shop", "other"]), refused(USAGE));
    assert_eq!(run(&folder, &["check", "--help"]), refused(USAGE));
}
