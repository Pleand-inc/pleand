use std::env;

use crate::helpers::{entries_of, state_of, written};

const VARIABLE: &str = "RECORDS_2";

fn records() -> Vec<(String, Vec<(String, String)>)> {
    let state = state_of(&[(
        "project.pleand",
        r#"environment develop { records: postgres(secret("RECORDS_{1 + 1}")) }"#,
    )]);
    entries_of(&state, &state.environments)
}

#[test]
fn a_name_that_is_computed() {
    let expected = written(&[(
        "develop",
        &[
            ("records", r#"postgres(secret("RECORDS_2"))"#),
            ("on_drift", "Fail"),
        ],
    )]);
    env::remove_var(VARIABLE);
    assert_eq!(records(), expected);
    env::set_var(VARIABLE, "a value that nobody may see");
    assert_eq!(records(), expected);
}
