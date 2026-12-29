#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

pub use crate::runs::{
    copy_of_the_example, faults, folder_of_the_test, lines, not_as_it_was_written, refused,
    replace, run, run_of, said, write, USAGE,
};
use crate::sum::sum_that_fits;

pub const PROJECT: &str = "environment develop { records: postgres(secret(\"A\")), shop: cafe24::Shop { mall: \"m\", app: secret(\"B\") } }\n";

const TOPS: &str = "let tops = cafe24::Category { name: \"T\" }";

pub fn generate(folder: &Path, entries: &str, options: &[&str]) {
    let state = format!("{TOPS}\nmanage shop {{\n{entries}\n}}\n");
    write(
        folder,
        &[("project.pleand", PROJECT), ("main.pleand", &state)],
    );
    let arguments = [&["generate", "--name", "next"], options].concat();
    let run = run(folder, &arguments);
    assert_eq!(run.status, Some(0), "{}", run.err);
}

pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn make_the_sum_fit(folder: &Path, migrations: &[&str]) {
    let folder = folder.join("migrations");
    let mut files: Vec<(&str, Vec<u8>)> = migrations
        .iter()
        .map(|name| {
            let path = folder.join(format!("{name}.migration"));
            (*name, fs::read(path).unwrap())
        })
        .collect();
    files.push(("snapshot", fs::read(folder.join("snapshot")).unwrap()));
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(name, bytes)| (*name, bytes.as_slice()))
        .collect();
    fs::write(folder.join("sum"), sum_that_fits(&files)).unwrap();
}
