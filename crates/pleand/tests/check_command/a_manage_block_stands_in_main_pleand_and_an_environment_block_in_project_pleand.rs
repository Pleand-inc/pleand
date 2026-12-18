use crate::helpers::{faults, folder_of_the_test, lines, run, write, MODULE, PROJECT};

const MANAGE: &str = "manage shop { }";

const ENVIRONMENT: &str = "environment develop { }";

const MANAGE_STANDS_IN_MAIN: &str =
    "error: a `manage` block stands in `main.pleand` at the top of the project";

const ENVIRONMENT_STANDS_IN_PROJECT: &str =
    "error: an `environment` block stands in `project.pleand` at the top of the project";

#[test]
fn a_manage_block_in_a_module() {
    let folder = folder_of_the_test("a_manage_block_in_a_module");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("main.pleand", MODULE),
            ("catalog/tees.pleand", MANAGE),
            ("catalog/main.pleand", MANAGE),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            MANAGE_STANDS_IN_MAIN,
            " --> catalog/main.pleand:1:1",
            MANAGE,
            "^^^^^^",
            MANAGE_STANDS_IN_MAIN,
            " --> catalog/tees.pleand:1:1",
            MANAGE,
            "^^^^^^",
        ]))
    );
}

#[test]
fn an_environment_block_outside_project_pleand() {
    let folder = folder_of_the_test("an_environment_block_outside_project_pleand");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("main.pleand", ENVIRONMENT),
            ("catalog/project.pleand", ENVIRONMENT),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            ENVIRONMENT_STANDS_IN_PROJECT,
            " --> catalog/project.pleand:1:1",
            ENVIRONMENT,
            "^^^^^^^^^^^",
            ENVIRONMENT_STANDS_IN_PROJECT,
            " --> main.pleand:1:1",
            ENVIRONMENT,
            "^^^^^^^^^^^",
        ]))
    );
}

#[test]
fn a_let_in_project_pleand() {
    let folder = folder_of_the_test("a_let_in_project_pleand");
    write(
        &folder,
        &[(
            "project.pleand",
            &format!("let mall = \"test-mall\"\n{ENVIRONMENT}\n"),
        )],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: `project.pleand` holds `environment` blocks alone",
            " --> project.pleand:1:1",
            "let mall = \"test-mall\"",
            "^^^",
        ]))
    );
}

#[test]
fn a_manage_block_in_project_pleand() {
    let folder = folder_of_the_test("a_manage_block_in_project_pleand");
    write(
        &folder,
        &[("project.pleand", &format!("{ENVIRONMENT}\n{MANAGE}\n"))],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: `project.pleand` holds `environment` blocks alone",
            " --> project.pleand:2:1",
            MANAGE,
            "^^^^^^",
        ]))
    );
}

#[test]
fn two_blocks_in_the_wrong_file() {
    let folder = folder_of_the_test("two_blocks_in_the_wrong_file");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            (
                "catalog/tees.pleand",
                "let a = 1\nmanage shop { }\nmanage stock { }\n",
            ),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            MANAGE_STANDS_IN_MAIN,
            " --> catalog/tees.pleand:2:1",
            MANAGE,
            "^^^^^^",
        ]))
    );
}

#[test]
fn a_block_in_the_wrong_file_after_a_fault_of_the_text() {
    let folder = folder_of_the_test("a_block_in_the_wrong_file_after_a_fault_of_the_text");
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            ("catalog/tees.pleand", "manage shop { }\nlet a = @\n"),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: `@` starts no word",
            " --> catalog/tees.pleand:2:9",
            "let a = @",
            "        ^",
        ]))
    );
}
