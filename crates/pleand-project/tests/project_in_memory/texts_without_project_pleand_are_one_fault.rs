use pleand_project::{things_in, Fault};

use crate::helpers::{texts, PROJECT};

#[test]
fn a_project_without_it_and_no_text_at_all() {
    let given: [&[(&str, &str)]; 3] = [
        &[("main.pleand", "@")],
        &[("catalog/project.pleand", PROJECT)],
        &[],
    ];
    for files in given {
        assert_eq!(
            things_in(&texts(files)).unwrap_err(),
            [Fault {
                file: "project.pleand".to_owned(),
                message: "the project holds no `project.pleand`".to_owned(),
                span: None,
            }]
        );
    }
}
