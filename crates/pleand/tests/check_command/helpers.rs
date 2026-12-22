#![cfg(test)]

pub use crate::runs::{
    copy_of_the_example, faults, folder_of_the_test, lines, not_as_it_was_written, refused,
    replace, run, said, write, Run, USAGE,
};

pub const PROJECT: &str = "environment develop { records: postgres(secret(\"A\")) }\n";

pub const MODULE: &str = "let a = 1\n";

pub const FAULT_OF_THE_TEXT: &str = "@\n";

pub fn checked(files: &str) -> Run {
    said(&format!("checked {files}, and 0 migrations"))
}

pub fn fault_of_the_text_in(file: &str) -> String {
    lines(&[
        "error: `@` starts no word",
        &format!(" --> {file}:1:1"),
        "@",
        "^",
    ])
}

pub fn name_not_in_reach(place: &str, line: &str, name: &str) -> String {
    let start = line.find(name).unwrap();
    lines(&[
        &format!("error: no name `{name}` is in reach"),
        &format!(" --> {place}"),
        line,
        &format!("{}{}", " ".repeat(start), "^".repeat(name.len())),
    ])
}

pub fn checked_with(test: &str, main: &str) -> Run {
    let folder = folder_of_the_test(test);
    write(
        &folder,
        &[("project.pleand", PROJECT), ("main.pleand", main)],
    );
    run(&folder, &["check"])
}

pub fn fault_at((line, before): (&str, &str), part: &str, message: &str) -> Run {
    let start = line.find(&format!("{before}{part}")).unwrap() + before.len();
    faults(&lines(&[
        &format!("error: {message}"),
        &format!(" --> main.pleand:1:{}", start + 1),
        line,
        &format!("{}{}", " ".repeat(start), "^".repeat(part.len())),
    ]))
}
