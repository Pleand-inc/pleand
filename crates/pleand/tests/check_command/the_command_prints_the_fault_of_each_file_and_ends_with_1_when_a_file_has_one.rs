use crate::helpers::{
    fault_of_the_text_in, faults, folder_of_the_test, run, write, FAULT_OF_THE_TEXT, PROJECT,
};

#[test]
fn two_files_with_a_fault_each() {
    let folder = folder_of_the_test("two_files_with_a_fault_each");
    write(
        &folder,
        &[
            ("shop/project.pleand", PROJECT),
            ("shop/main.pleand", FAULT_OF_THE_TEXT),
            ("shop/catalog/tees.pleand", FAULT_OF_THE_TEXT),
        ],
    );
    assert_eq!(
        run(&folder, &["check", "shop"]),
        faults(&format!(
            "{}{}",
            fault_of_the_text_in("catalog/tees.pleand"),
            fault_of_the_text_in("main.pleand")
        ))
    );
}

#[cfg(unix)]
#[test]
fn the_folder_of_the_project_that_cannot_be_listed() {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt;

    use crate::helpers::lines;

    let folder = folder_of_the_test("the_folder_of_the_project_that_cannot_be_listed");
    let shop = folder.join("shop");
    write(&folder, &[("shop/project.pleand", PROJECT)]);
    fs::set_permissions(&shop, Permissions::from_mode(0o100)).unwrap();
    let reason = fs::read_dir(&shop).unwrap_err();
    let checked = run(&folder, &["check", "shop"]);
    fs::set_permissions(&shop, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        checked,
        faults(&lines(&[
            &format!("error: the folder could not be read: {reason}"),
            " --> .",
        ]))
    );
}

#[cfg(unix)]
#[test]
fn a_file_and_a_folder_that_cannot_be_read() {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt;

    use crate::helpers::{lines, MODULE};

    let folder = folder_of_the_test("a_file_and_a_folder_that_cannot_be_read");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("main.pleand", MODULE),
            ("catalog/tees.pleand", MODULE),
        ],
    );
    let file = folder.join("main.pleand");
    let catalog = folder.join("catalog");
    fs::set_permissions(&file, Permissions::from_mode(0o000)).unwrap();
    fs::set_permissions(&catalog, Permissions::from_mode(0o000)).unwrap();
    let reason_of_the_file = fs::read(&file).unwrap_err();
    let reason_of_the_folder = fs::read_dir(&catalog).unwrap_err();
    let checked = run(&folder, &["check"]);
    fs::set_permissions(&file, Permissions::from_mode(0o644)).unwrap();
    fs::set_permissions(&catalog, Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        checked,
        faults(&lines(&[
            &format!("error: the folder could not be read: {reason_of_the_folder}"),
            " --> catalog",
            &format!("error: the file could not be read: {reason_of_the_file}"),
            " --> main.pleand",
        ]))
    );
}
