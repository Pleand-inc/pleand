use crate::helpers::{
    checked, folder_of_the_test, refused, run, write, FAULT_OF_THE_TEXT, MODULE, PROJECT,
};

#[test]
fn a_folder_that_is_given() {
    let folder = folder_of_the_test("a_folder_that_is_given");
    write(
        &folder,
        &[
            ("project.pleand", FAULT_OF_THE_TEXT),
            ("shop/project.pleand", PROJECT),
            ("shop/main.pleand", MODULE),
        ],
    );
    assert_eq!(
        run(&folder, &["check", "shop"]),
        checked("2 files, which manage 0 things")
    );
}

#[test]
fn no_folder_is_given() {
    let folder = folder_of_the_test("no_folder_is_given");
    write(
        &folder,
        &[("project.pleand", PROJECT), ("main.pleand", MODULE)],
    );
    assert_eq!(
        run(&folder, &["check"]),
        checked("2 files, which manage 0 things")
    );
}

#[test]
fn a_folder_without_project_pleand_below_a_project() {
    let folder = folder_of_the_test("a_folder_without_project_pleand_below_a_project");
    write(
        &folder,
        &[
            ("shop/project.pleand", PROJECT),
            ("shop/catalog/tees.pleand", FAULT_OF_THE_TEXT),
        ],
    );
    assert_eq!(
        run(&folder.join("shop/catalog"), &["check"]),
        refused("error: the folder `.` holds no `project.pleand`\n")
    );
}

#[test]
fn a_path_that_is_no_folder() {
    let folder = folder_of_the_test("a_path_that_is_no_folder");
    write(
        &folder,
        &[
            ("shop/project.pleand", PROJECT),
            ("shop/main.pleand", FAULT_OF_THE_TEXT),
        ],
    );
    assert_eq!(
        run(&folder, &["check", "missing"]),
        refused("error: `missing` is no folder\n")
    );
    assert_eq!(
        run(&folder, &["check", "shop/main.pleand"]),
        refused("error: `shop/main.pleand` is no folder\n")
    );
}
