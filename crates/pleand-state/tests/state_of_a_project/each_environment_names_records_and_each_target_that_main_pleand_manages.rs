use crate::helpers::{assert_faults, following, PROJECT, TOPS};

#[test]
fn one_environment_of_two_that_lacks_a_target() {
    let project = r#"environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "m" } }
environment main { records: postgres(secret("B")) }"#;
    assert_faults(
        &format!("{TOPS}manage shop {{ tops }}"),
        project,
        &[(
            PROJECT,
            following(project, "environment ", "main"),
            &["`main` does not name `shop`"],
        )],
    );
}

#[test]
fn an_environment_that_lacks_all() {
    let project = "environment develop { }";
    assert_faults(
        &format!("{TOPS}manage shop {{ tops }}\nmanage other {{ }}"),
        project,
        &[(
            PROJECT,
            following(project, "environment ", "develop"),
            &["does not name `records`, `shop` and `other`"],
        )],
    );
}
