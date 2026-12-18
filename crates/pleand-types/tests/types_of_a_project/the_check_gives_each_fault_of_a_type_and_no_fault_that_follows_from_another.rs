use crate::helpers::{assert_faults, assert_one_fault, following, only};

#[test]
fn faults_of_their_own() {
    let text = r#"let a: Int = "1"
let b: Text = 2
fn f(n: Int) -> Int { "{!n}" }"#;
    assert_faults(
        &[("main.pleand", text)],
        &[
            ("main.pleand", only(text, r#""1""#), &["`Int`", "`Text`"]),
            ("main.pleand", only(text, "2"), &["`Text`", "`Int`"]),
            ("main.pleand", only(text, r#""{!n}""#), &["`Int`", "`Text`"]),
            ("main.pleand", following(text, "!", "n"), &["`!`", "`Int`"]),
        ],
    );
}

#[test]
fn a_value_with_a_fault_that_is_used() {
    let text = r#"let a = 1 + "1"
let b: Text = a
let c = a.name
let d = [a, 1]
let e = a(1)
let g = match a { "x" => 1, _ => 2 }
let h = "{a}"
let i = a + 1
let j = a.map(|x| x)"#;
    assert_one_fault(text, only(text, r#""1""#), &["`Int`", "`Text`"]);
}

#[test]
fn a_value_that_is_open_and_stands_in_a_wrong_place() {
    let text = "let a: Int = []";
    assert_one_fault(text, only(text, "[]"), &["`Int`", "`List<_>`"]);
}

#[test]
fn a_name_of_a_pattern_with_a_fault() {
    let text = "let a = match (1, 2) { (b, c, d) => d, _ => 2 }";
    assert_one_fault(text, only(text, "(b, c, d)"), &["`(Int, Int)`"]);
}

#[test]
fn a_parameter_whose_type_has_a_fault() {
    let text = "fn f(a: List) -> Int { a.len() }";
    assert_one_fault(text, only(text, "List"), &["`List` takes 1 type "]);
}

#[test]
fn a_written_type_after_a_fault() {
    let text = r#"let a: Int = "1"
let b: Text = a
fn f() -> Int { "1" }
let c: Text = f()"#;
    let int_and_text = &["`Int`", "`Text`"];
    assert_faults(
        &[("main.pleand", text)],
        &[
            (
                "main.pleand",
                following(text, "let a: Int = ", r#""1""#),
                int_and_text,
            ),
            (
                "main.pleand",
                following(text, "let b: Text = ", "a"),
                int_and_text,
            ),
            (
                "main.pleand",
                following(text, "fn f() -> Int { ", r#""1""#),
                int_and_text,
            ),
            (
                "main.pleand",
                following(text, "let c: Text = ", "f()"),
                int_and_text,
            ),
        ],
    );
}

#[test]
fn parts_that_are_given_to_a_value_with_a_fault() {
    for argument in [
        "|price| price.amount",
        "[2, true]",
        "(|price| price.amount, 2)",
    ] {
        let text = format!("let a = 1({argument})");
        assert_one_fault(&text, following(&text, "let a = ", "1"), &["`Int`"]);
    }
}

#[test]
fn a_whole_whose_part_has_a_fault() {
    for (whole, lead) in [
        (r#"[1, "a"]"#, "[1, "),
        (r#"if true { 1 + "a" } else { 2 }"#, "+ "),
        (r#"if true { 1 } else { 2 + "a" }"#, "+ "),
        (r#"!(1 + "a")"#, "+ "),
        (r#"match 1 { 1 => 1 + "a", _ => 2 }"#, "+ "),
        (r#"match 1 { 1 => 1, _ => 2 + "a" }"#, "+ "),
    ] {
        let text = format!("let a = {whole}\nlet b: List<Text> = a");
        assert_one_fault(
            &text,
            following(&text, lead, r#""a""#),
            &["`Int`", "`Text`"],
        );
    }
}

#[test]
fn a_whole_without_a_fault_that_stands_in_a_wrong_place() {
    for whole in ["if true { 1 } else { 2 }", "match 1 { 1 => 1, _ => 2 }"] {
        let text = format!("let a = {whole}\nlet b: Text = a");
        assert_one_fault(
            &text,
            following(&text, "let b: Text = ", "a"),
            &["`Text`", "`Int`"],
        );
    }
}
