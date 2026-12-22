use pleand_project::{things_in, Texts};

use crate::helpers::{files_of, texts, PROJECT};

const FAULT: &str = "let a = @";

#[test]
fn a_file_and_a_folder_of_one_name() {
    let files = ["main.pleand", "catalog.pleand", "catalog/tees.pleand"];
    for [first, second, third] in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut given = Texts::new();
        for place in [first, second, third] {
            given.extend(texts(&[(files[place], FAULT)]));
        }
        given.extend(texts(&[("project.pleand", PROJECT)]));
        assert_eq!(
            files_of(&things_in(&given).unwrap_err()),
            ["catalog/tees.pleand", "catalog.pleand", "main.pleand"]
        );
    }
}
