#![cfg(test)]

use std::path::Path;
use std::process::Command;

use crate::helpers::{checked, folder_of_the_test, run, write, PROJECT};

const PARTS: usize = 200_000;

const TOO_DEEP: &str = "error: the text is nested too deep: 256 levels at most";

const NAME_IN_REACH: &str = "let b = 1\n";

fn deep_files() -> [(&'static str, String); 6] {
    [
        (" + b", format!("let a = b{}\n", " + b".repeat(PARTS))),
        (".x", format!("let a = b{}\n", ".x".repeat(PARTS))),
        ("()", format!("let a = b{}\n", "()".repeat(PARTS))),
        (".m()", format!("let a = b{}\n", ".m()".repeat(PARTS))),
        (
            "(",
            format!("let a = {}1{}\n", "(".repeat(PARTS), ")".repeat(PARTS)),
        ),
        ("!", format!("let a = {}b\n", "!".repeat(PARTS))),
    ]
    .map(|(part, row)| (part, row + NAME_IN_REACH))
}

fn assert_one_fault_of_depth(folder: &Path, part: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_pleand"))
        .arg("check")
        .current_dir(folder)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{PARTS} times {part:?}: the command ended with {}",
        output.status
    );
    assert!(output.stdout.is_empty(), "{PARTS} times {part:?}");
    let err = String::from_utf8(output.stderr).unwrap();
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 4, "{PARTS} times {part:?}");
    assert_eq!(lines[0], TOO_DEEP, "{PARTS} times {part:?}");
    assert!(
        lines[1].starts_with(" --> main.pleand:1:"),
        "{PARTS} times {part:?}: {:?}",
        lines[1]
    );
}

#[test]
fn a_row_and_a_nesting_of_200_000_parts() {
    let folder = folder_of_the_test("a_row_and_a_nesting_of_200_000_parts");
    for (part, text) in deep_files() {
        write(
            &folder,
            &[("project.pleand", PROJECT), ("main.pleand", &text)],
        );
        assert_one_fault_of_depth(&folder, part);
    }
}

#[test]
fn a_file_that_is_long_and_not_deep() {
    let folder = folder_of_the_test("a_file_that_is_long_and_not_deep");
    let list = format!("let a = [{}]\n", "1,".repeat(PARTS));
    write(
        &folder,
        &[("project.pleand", PROJECT), ("main.pleand", &list)],
    );
    assert_eq!(
        run(&folder, &["check"]),
        checked("2 files, which manage 0 things")
    );
}
