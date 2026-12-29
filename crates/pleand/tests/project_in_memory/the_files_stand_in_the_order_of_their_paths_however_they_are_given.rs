use pleand_project::things_in;

use crate::helpers::{
    as_the_command_prints, faults, folder_of_the_test, run, texts_in, write, PROJECT,
};

#[test]
fn a_capital_letter_a_sign_and_a_letter_outside_ascii() {
    let folder = folder_of_the_test("a_capital_letter_a_sign_and_a_letter_outside_ascii");
    write(&folder, &[("project.pleand", PROJECT)]);
    for file in ["나.pleand", "a.pleand", "a-b.pleand", "B.pleand"] {
        write(&folder, &[(file, "let a = @")]);
    }
    let texts = texts_in(&folder);
    let of_the_things = things_in(&texts).unwrap_err();
    let files: Vec<&str> = of_the_things
        .iter()
        .map(|fault| fault.file.as_str())
        .collect();
    assert_eq!(files, ["B.pleand", "a-b.pleand", "a.pleand", "나.pleand"]);
    assert_eq!(
        run(&folder, &["generate"]),
        faults(&as_the_command_prints(&of_the_things, &texts))
    );
}
