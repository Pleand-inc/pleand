use crate::helpers::{copy_of_the_example, folder_of_the_test, refused, run, USAGE};

#[test]
fn each_of_these_command_lines() {
    let folder = folder_of_the_test("each_of_these_command_lines_of_plan");
    copy_of_the_example(&folder);
    let cases: [(&[&str], &str); 6] = [
        (
            &[],
            "`plan` needs `--after <migration>`, or `--after nothing` for a new environment",
        ),
        (&["--env", "develop"], "`plan` has no option `--env`"),
        (&["--after"], "`--after` needs a value"),
        (
            &["--after", "nothing", "--after", "nothing"],
            "`--after` is given twice",
        ),
        (
            &["one", "two", "--after", "nothing"],
            "`plan` takes one folder, and `two` is the second",
        ),
        (
            &["--after", "nothing", "--delete"],
            "`plan` has no option `--delete`",
        ),
    ];
    for (arguments, message) in cases {
        let arguments = [&["plan"], arguments].concat();
        assert_eq!(
            run(&folder, &arguments),
            refused(&format!("error: {message}\n{USAGE}"))
        );
    }
}

#[test]
fn a_folder_that_is_no_project() {
    let folder = folder_of_the_test("a_folder_that_is_no_project_of_plan");
    let planned = run(&folder, &["plan", "--after", "nothing"]);
    assert_eq!(planned.status, Some(2));
    assert_eq!(planned.out, "");
    assert_eq!(planned, run(&folder, &["check"]));
}
