#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const USAGE: &str = "usage: pleand <command>

commands:
  check [<folder>]  checks the text of the project in <folder>, or in the folder where it runs
";

pub const PROJECT: &str = "environment develop { records: postgres(secret(\"A\")) }\n";

pub const MODULE: &str = "let a = 1\n";

pub const FAULT_OF_THE_TEXT: &str = "@\n";

#[derive(Debug, PartialEq, Eq)]
pub struct Run {
    pub status: Option<i32>,
    pub out: String,
    pub err: String,
}

pub fn folder_of_the_test(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

pub fn write(folder: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = folder.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

pub fn run(folder: &Path, arguments: &[&str]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_pleand"))
        .args(arguments)
        .current_dir(folder)
        .output()
        .unwrap();
    Run {
        status: output.status.code(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

pub fn lines(lines: &[&str]) -> String {
    lines.iter().flat_map(|line| [line, "\n"]).collect()
}

pub fn checked(files: &str) -> Run {
    Run {
        status: Some(0),
        out: format!(
            "checked the text, the names, the types, the recursion, the values, the references and the environments of {files}; their migrations were not checked\n"
        ),
        err: String::new(),
    }
}

pub fn faults(err: &str) -> Run {
    Run {
        status: Some(1),
        out: String::new(),
        err: err.to_owned(),
    }
}

pub fn refused(err: &str) -> Run {
    Run {
        status: Some(2),
        out: String::new(),
        err: err.to_owned(),
    }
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
