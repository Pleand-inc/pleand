use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn each_pattern() {
    let text = r#"enum Shipping { Free, Fixed(Int) }
fn f(a: Int, b: Text, c: Bool, d: Shipping, e: (Int, Text), g: List<Int>) -> Int { match a { 1 => match b { "a" => 1, _ => 2 }, -1 => match c { true => 1, false => 2 }, x => match d { Free => x, Fixed(n) => match e { (m, t) => match g { [] => n + m, [first, ..rest] => first + rest.len() } } } } }"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_pattern_of_another_type() {
    for (item, lead, value, names) in [
        (
            r#"let a = match 1 { "1" => 1, _ => 2 }"#,
            "{ ",
            r#""1""#,
            ["`Int`", "`Text`"],
        ),
        (
            r#"let a = match "1" { 1 => 1, _ => 2 }"#,
            r#""1" { "#,
            "1",
            ["`Text`", "`Int`"],
        ),
        (
            "let a = match 1 { true => 1, _ => 2 }",
            "{ ",
            "true",
            ["`Int`", "`Bool`"],
        ),
        (
            "let a = match S { Free => 1, _ => 2 }",
            "match S { ",
            "Free",
            ["`Size`", "`Shipping`"],
        ),
        (
            "let a = match (1, 2) { (b, c, d) => 1, _ => 2 }",
            "{ ",
            "(b, c, d)",
            ["`(Int, Int)`", "`(_, _, _)`"],
        ),
        (
            "let a = match 1 { [] => 1, _ => 2 }",
            "{ ",
            "[]",
            ["`Int`", "`List<_>`"],
        ),
        (
            r#"let a = match Fixed(1) { Fixed("1") => 1, _ => 2 }"#,
            "Fixed(",
            r#""1""#,
            ["`Int`", "`Text`"],
        ),
    ] {
        let text = with(
            "enum Shipping { Free, Fixed(Int) }\nenum Size { S, M }",
            item,
        );
        assert_one_fault(&text, following(&text, lead, value), &names);
    }
}

#[test]
fn a_variant_with_another_count_of_patterns() {
    for (item, pattern, says) in [
        (
            "let a = match Fixed(1) { Fixed => 1, _ => 2 }",
            "Fixed",
            "`Fixed` holds 1 value,",
        ),
        (
            "let a = match Fixed(1) { Fixed(b, c) => 1, _ => 2 }",
            "Fixed(b, c)",
            "`Fixed` holds 1 value,",
        ),
        (
            "let a = match Fixed(1) { Free(b) => 1, _ => 2 }",
            "Free(b)",
            "`Free` holds no value,",
        ),
    ] {
        let text = with("enum Shipping { Free, Fixed(Int) }", item);
        assert_one_fault(
            &text,
            following(&text, "let a = match Fixed(1) { ", pattern),
            &[says],
        );
    }
}
