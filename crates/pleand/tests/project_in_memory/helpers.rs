#![cfg(test)]

use std::fs;
use std::path::Path;

use pleand_project::{Fault, Texts};
use pleand_syntax::printed;

pub use crate::runs::{copy_of_the_example, faults, folder_of_the_test, replace, run, write};
use crate::sum::sum_that_fits;

pub const PROJECT: &str = "environment develop { records: postgres(secret(\"A\")), shop: cafe24::Shop { mall: \"m\", app: secret(\"B\") }, stock: cafe24::Shop { mall: \"n\", app: secret(\"B\") } }\n";

pub fn texts_in(folder: &Path) -> Texts {
    texts_below(folder, "")
}

fn texts_below(folder: &Path, start: &str) -> Texts {
    fs::read_dir(folder)
        .unwrap()
        .flat_map(|entry| {
            let path = entry.unwrap().path();
            let shown = format!("{start}{}", path.file_name().unwrap().to_str().unwrap());
            if path.is_dir() {
                texts_below(&path, &format!("{shown}/"))
            } else {
                Texts::from([(shown, fs::read(&path).unwrap())])
            }
        })
        .collect()
}

pub fn as_the_command_prints(faults: &[Fault], texts: &Texts) -> String {
    faults
        .iter()
        .map(|fault| printed(fault, &fault.file, &texts[&fault.file]))
        .collect()
}

pub fn make_the_sum_of_the_example_fit(folder: &Path) {
    let texts = texts_in(&folder.join("migrations"));
    let files = [
        ("0001_first", "0001_first.migration"),
        ("0002_tees", "0002_tees.migration"),
        ("snapshot", "snapshot"),
    ]
    .map(|(name, file)| (name, texts[file].as_slice()));
    fs::write(folder.join("migrations/sum"), sum_that_fits(&files)).unwrap();
}
