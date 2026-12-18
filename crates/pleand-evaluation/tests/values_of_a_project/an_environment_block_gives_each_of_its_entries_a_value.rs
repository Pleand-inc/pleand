use crate::helpers::{assert_faults, entries_of, only, state_of, written};

const PROJECT: &str = "project.pleand";

#[test]
fn an_environment_with_a_target() {
    let state = state_of(&[
        (
            PROJECT,
            r#"environment develop { on_drift: Revert, shop: cafe24::Shop { mall: "test-{names::mall}", app: secret("APP") } }"#,
        ),
        ("names.pleand", r#"let mall = "mall""#),
    ]);
    assert_eq!(
        entries_of(&state, &state.environments),
        written(&[(
            "develop",
            &[
                ("on_drift", "Revert"),
                (
                    "shop",
                    r#"cafe24::Shop { mall: "test-mall", app: secret("APP") }"#
                ),
            ]
        )])
    );
}

#[test]
fn an_environment_without_on_drift() {
    let state = state_of(&[(
        PROJECT,
        r#"environment develop { records: postgres(secret("A")) }"#,
    )]);
    assert_eq!(
        entries_of(&state, &state.environments),
        written(&[(
            "develop",
            &[
                ("records", r#"postgres(secret("A"))"#),
                ("on_drift", "Fail")
            ]
        )])
    );
}

#[test]
fn an_entry_that_cannot_be_computed() {
    let text =
        r#"environment develop { shop: cafe24::Shop { mall: "{div(1, 0)}", app: secret("APP") } }"#;
    assert_faults(
        &[(PROJECT, text)],
        &[(PROJECT, only(text, "div(1, 0)"), &[])],
    );
}
