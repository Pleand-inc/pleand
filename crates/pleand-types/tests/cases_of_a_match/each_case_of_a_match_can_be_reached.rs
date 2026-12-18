use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn a_case_after_those_that_take_its_values() {
    for (item, lead, pattern) in [
        ("let a = match S { S => 1, M => 2, _ => 3 }", "2, ", "_"),
        ("let a = match 1 { 1 => 1, 1 => 2, _ => 3 }", "1, ", "1"),
        ("let a = match 1 { n => 1, 2 => 2 }", "1, ", "2"),
        (
            "let a = match (S, 1) { (S, _) => 1, (S, 1) => 2, _ => 3 }",
            "1, ",
            "(S, 1)",
        ),
        (
            "let a = match [1] { [] => 1, [_, ..rest] => 2, [_, _] => 3 }",
            "2, ",
            "[_, _]",
        ),
    ] {
        let text = with("enum Size { S, M }", item);
        assert_one_fault(
            &text,
            following(&text, lead, pattern),
            &["no value reaches this case"],
        );
    }
}

#[test]
fn a_case_that_takes_one_value_more() {
    let text = "enum Size { S, M }\nlet a = match (S, 1) { (S, 1) => 1, (_, 1) => 2, _ => 3 }";
    assert_no_fault(&[("main.pleand", text)]);
}
