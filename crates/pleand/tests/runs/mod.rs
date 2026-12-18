#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const USAGE: &str = "usage: pleand <command>

commands:
  check [<folder>]               checks the project in <folder>, or in the folder where it runs
  generate [<folder>] <options>  writes the next migration of that project
  plan [<folder>] <options>      prints what an environment would get, and carries out nothing

options of generate:
  --name <name>         the name of the migration
  --delete              agrees to each deletion
  --rename <old>=<new>  says that the thing at the address <old> has the address <new> now
  --no-rename           says that no other thing has a new address

options of plan, of which it takes one:
  --env <name>          the environment, whose records say what it has
  --after <migration>   the last migration that an environment has, or `nothing`
";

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

pub fn run_of(output: Output) -> Run {
    Run {
        status: output.status.code(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

pub fn run(folder: &Path, arguments: &[&str]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_pleand"))
        .args(arguments)
        .current_dir(folder)
        .output()
        .unwrap();
    run_of(output)
}

pub fn lines(lines: &[&str]) -> String {
    lines.iter().flat_map(|line| [line, "\n"]).collect()
}

pub fn said(line: &str) -> Run {
    Run {
        status: Some(0),
        out: format!("{line}\n"),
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

pub fn copy_of_the_example(folder: &Path) {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/shop");
    for file in [
        "main.pleand",
        "project.pleand",
        "migrations/0001_first.migration",
        "migrations/0002_tees.migration",
        "migrations/snapshot",
        "migrations/sum",
    ] {
        let text = fs::read_to_string(example.join(file)).unwrap();
        write(folder, &[(file, &text)]);
    }
}

pub fn replace(file: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(file).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from} in {text}");
    fs::write(file, text.replace(from, to)).unwrap();
}

pub fn not_as_it_was_written(file: &str) -> String {
    lines(&[
        "error: the file is not as `pleand generate` wrote it. Give the folder `migrations` the files that git has, take out of it the files that git does not have, and run `pleand generate` again",
        &format!(" --> migrations/{file}"),
    ])
}
