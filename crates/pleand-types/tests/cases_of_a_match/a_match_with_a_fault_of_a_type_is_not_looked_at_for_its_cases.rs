use crate::helpers::{assert_faults, assert_one_fault, following, only};

#[test]
fn a_pattern_of_another_type() {
    let text = r#"let a = match 1 { "1" => 1 }"#;
    assert_one_fault(text, only(text, r#""1""#), &["`Int`", "`Text`"]);
}

#[test]
fn a_value_with_a_fault() {
    let text = r#"let a = match 1 + "1" { 2 => 1, 2 => 2 }"#;
    assert_one_fault(text, only(text, r#""1""#), &["`Int`", "`Text`"]);
}

#[test]
fn a_case_whose_value_has_a_fault() {
    let text = "enum Size { S, M }\nlet a = match S { S => 1 + \"1\" }";
    assert_faults(
        &[("main.pleand", text)],
        &[
            ("main.pleand", following(text, "match ", "S"), &["`M`"]),
            ("main.pleand", only(text, r#""1""#), &["`Int`", "`Text`"]),
        ],
    );
}

#[test]
fn a_pattern_of_another_type_whose_parts_fit() {
    for pattern in ["(1, 2)", "[1]"] {
        let text = format!("let a = match 1 {{ {pattern} => 1 }}");
        assert_one_fault(&text, following(&text, "{ ", pattern), &["`Int`"]);
    }
}

#[test]
fn a_part_of_a_pattern_of_another_type() {
    for (value, pattern, part) in [
        ("(1, 2)", r#"("a", 1)"#, r#""a""#),
        ("(1, 2)", r#"(1, "a")"#, r#""a""#),
        ("[1]", r#"["a", 1]"#, r#""a""#),
        ("Some(1)", r#"Some("a")"#, r#""a""#),
    ] {
        let text = format!("let a = match {value} {{ {pattern} => 1 }}");
        assert_one_fault(&text, only(&text, part), &["`Int`", "`Text`"]);
    }
}

#[test]
fn a_value_a_part_of_which_has_a_fault() {
    let text = "let a = [1, \"a\"]\nlet b = match a { [] => 1 }";
    assert_one_fault(text, only(text, r#""a""#), &["`Int`", "`Text`"]);
}
