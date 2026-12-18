#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub use crate::runs::{
    copy_of_the_example, faults, folder_of_the_test, lines, not_as_it_was_written, refused,
    replace, run, run_of, said, write, USAGE,
};

pub const PROJECT: &str = "environment develop { records: postgres(secret(\"A\")), shop: cafe24::Shop { mall: \"m\", app: secret(\"B\") } }\n";

pub const NOT_IN_THE_SUM: &str = "`sum` does not name this migration. Give the folder `migrations` the files that git has, take out of it the files that git does not have, and run `pleand generate` again";

pub fn shop_with(entries: &[(&str, &str)]) -> String {
    let entries: Vec<String> = entries
        .iter()
        .map(|(entry, name)| format!("  {entry}: cafe24::Category {{ name: \"{name}\" }},\n"))
        .collect();
    format!("manage shop {{\n{}}}\n", entries.concat())
}

pub fn write_the_state(folder: &Path, entries: &[(&str, &str)]) {
    write(
        folder,
        &[
            ("project.pleand", PROJECT),
            ("main.pleand", &shop_with(entries)),
        ],
    );
}

pub fn generate_the_first(folder: &Path, entries: &[(&str, &str)]) {
    write_the_state(folder, entries);
    let run = run(folder, &["generate", "--name", "first"]);
    assert_eq!(run.status, Some(0), "{}", run.err);
}

pub fn files_of_the_migrations(folder: &Path) -> BTreeMap<String, String> {
    let Ok(listing) = fs::read_dir(folder.join("migrations")) else {
        return BTreeMap::new();
    };
    listing
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read_to_string(entry.path()).unwrap())
        })
        .collect()
}

pub fn operations_in(folder: &Path, file: &str) -> Vec<String> {
    let text = fs::read_to_string(folder.join("migrations").join(file)).unwrap();
    text.lines().skip(3).map(ToOwned::to_owned).collect()
}
