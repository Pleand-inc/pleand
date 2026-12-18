use crate::helpers::{assert_no_fault, assert_one_fault, following, only};

#[test]
fn one_type() {
    let text = r#"let a: Int = if 1 < 2 { 1 } else if true { 2 } else { 3 }
let b: Text = match a { 1 => "one", _ => "more" }"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_condition_of_another_type() {
    let text = "let a = if 1 { 1 } else { 2 }";
    assert_one_fault(text, following(text, "if ", "1"), &["`Bool`", "`Int`"]);
}

#[test]
fn sides_and_cases_of_two_types() {
    for text in [
        r#"let a = if true { 1 } else { "2" }"#,
        r#"let a = if true { 1 } else if false { 2 } else { "2" }"#,
        r#"let a = match 1 { 1 => 1, _ => "2" }"#,
    ] {
        assert_one_fault(text, only(text, r#""2""#), &["`Int`", "`Text`"]);
    }
}

#[test]
fn a_whole_whose_type_is_written() {
    for text in [
        r#"let a: Int = if true { "1" } else { 2 }"#,
        r#"let a: Int = match 1 { 1 => "1", _ => 2 }"#,
    ] {
        assert_one_fault(text, only(text, r#""1""#), &["`Int`", "`Text`"]);
    }
}
