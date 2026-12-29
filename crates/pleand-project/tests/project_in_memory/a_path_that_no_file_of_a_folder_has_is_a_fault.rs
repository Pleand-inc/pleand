use pleand_project::things_in;

use crate::helpers::{example, files_of, texts, with, PROJECT};

#[test]
fn each_such_path() {
    for path in [
        "./main.pleand",
        "/main.pleand",
        "catalog//tees.pleand",
        "../main.pleand",
        "catalog/../notes.txt",
        "",
    ] {
        let faults = things_in(&with(&example(), &[(path, "let a = 1")])).unwrap_err();
        assert_eq!(files_of(&faults), [path]);
        assert_eq!(faults[0].span, None);
    }
}

#[test]
fn such_a_path_beside_faults_of_the_texts_and_a_fault_of_a_name() {
    let texts = texts(&[
        ("project.pleand", PROJECT),
        ("bags.pleand", "let a = @"),
        ("main.pleand", "let a = @"),
        ("tees.pleand", "let b = lost"),
        ("catalog//tees.pleand", "let a = 1"),
    ]);
    assert_eq!(
        files_of(&things_in(&texts).unwrap_err()),
        ["bags.pleand", "catalog//tees.pleand", "main.pleand"]
    );
}
