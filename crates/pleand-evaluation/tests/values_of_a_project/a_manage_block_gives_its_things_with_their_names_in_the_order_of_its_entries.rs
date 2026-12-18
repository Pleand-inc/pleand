use crate::helpers::{entries_of, state_of, written, MAIN};

const A: &str = r#"cafe24::Category { name: "A" }"#;

#[test]
fn each_form_of_an_entry() {
    let state = state_of(&[(
        MAIN,
        r#"let tops = cafe24::Category { name: "A" }
let more = ["b", "c"].map(|key| (key, cafe24::Category { name: key }))
manage shop { ..more, tops, other: cafe24::Category { name: "D" } }"#,
    )]);
    assert_eq!(
        entries_of(&state, &state.blocks),
        written(&[(
            "shop",
            &[
                ("b", r#"cafe24::Category { name: "b" }"#),
                ("c", r#"cafe24::Category { name: "c" }"#),
                ("tops", A),
                ("other", r#"cafe24::Category { name: "D" }"#),
            ]
        )])
    );
}

#[test]
fn two_blocks_and_one_without_an_entry() {
    let state = state_of(&[(
        MAIN,
        r#"let tops = cafe24::Category { name: "A" }
manage shop { tops }
manage other { tops }
manage empty { }"#,
    )]);
    assert_eq!(
        entries_of(&state, &state.blocks),
        written(&[
            ("shop", &[("tops", A)]),
            ("other", &[("tops", A)]),
            ("empty", &[]),
        ])
    );
}

#[test]
fn two_names_that_stand_alone_in_another_order_than_their_values() {
    let state = state_of(&[(
        MAIN,
        r#"let first = cafe24::Category { name: "A" }
let second = cafe24::Category { name: "B" }
manage shop { second, first }"#,
    )]);
    assert_eq!(
        entries_of(&state, &state.blocks),
        written(&[(
            "shop",
            &[
                ("second", r#"cafe24::Category { name: "B" }"#),
                ("first", A)
            ]
        )])
    );
}
