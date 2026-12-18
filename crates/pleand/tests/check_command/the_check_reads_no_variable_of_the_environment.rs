use std::process::{Command, Output};

use crate::helpers::{checked, folder_of_the_test, write, Run, PROJECT};

fn run_of(output: Output) -> Run {
    Run {
        status: output.status.code(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

#[test]
fn a_variable_that_holds_no_address() {
    let folder = folder_of_the_test("a_variable_that_holds_no_address");
    write(&folder, &[("project.pleand", PROJECT)]);
    let mut command = Command::new(env!("CARGO_BIN_EXE_pleand"));
    command.arg("check").current_dir(&folder);
    let with_it = command.env("A", "no address").output().unwrap();
    let without_it = command.env_remove("A").output().unwrap();
    for output in [with_it, without_it] {
        assert_eq!(run_of(output), checked("1 file, which manages 0 things"));
    }
}
