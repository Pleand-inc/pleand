use crate::helpers::{assert_no_fault, assert_one_fault, faults, following, with};

#[test]
fn cases_that_take_every_value() {
    for cases in [
        "match a { S => 1, M => 2 }",
        "match b { Free => 1, Fixed(n) => n }",
        "match c { true => 1, false => 2 }",
        "match d { None => 1, Some(true) => 2, Some(false) => 3 }",
        "match e { 1 => 1, n => n }",
        "match g { (S, _) => 1, (M, true) => 2, (_, false) => 3 }",
        "match h { [] => 1, [n] => n, [n, ..rest] => n }",
        "match h { all => 1 }",
    ] {
        let text = with(
            "enum Size { S, M }\nenum Shipping { Free, Fixed(Int) }",
            &format!(
                "fn f(a: Size, b: Shipping, c: Bool, d: Option<Bool>, e: Int, g: (Size, Bool), h: List<Int>) -> Int {{ {cases} }}"
            ),
        );
        assert_no_fault(&[("main.pleand", &text)]);
    }
}

#[test]
fn a_variant_that_no_case_takes() {
    for (item, value, missing) in [
        ("let a = match S { S => 1 }", "S", "`M`"),
        ("let a = match Free { Free => 1 }", "Free", "`Fixed(_)`"),
        (
            "let a = match Fixed(1) { Free => 1, Fixed(1) => 2 }",
            "Fixed(1)",
            "`Fixed(_)`",
        ),
    ] {
        let text = with(
            "enum Size { S, M }\nenum Shipping { Free, Fixed(Int) }",
            item,
        );
        assert_one_fault(&text, following(&text, "match ", value), &[missing]);
    }
}

#[test]
fn several_variants_that_no_case_takes() {
    let text = "enum Size { S, M, L, Xl }\nlet a = match S { M => 1 }";
    assert_one_fault(text, following(text, "match ", "S"), &["`S`"]);
    let message = faults(&[("main.pleand", text)])[0].to_string();
    for later in ["L", "Xl"] {
        assert!(
            !message.contains(later),
            "{text:?} gave the message {message:?}, which names {later:?}"
        );
    }
}

#[test]
fn a_value_inside_another() {
    for (item, value, missing) in [
        (
            "let a = match (S, true) { (S, _) => 1, (_, true) => 2 }",
            "(S, true)",
            "`(M, false)`",
        ),
        (
            "let a = match Some(S) { None => 1, Some(S) => 2 }",
            "Some(S)",
            "`Some(M)`",
        ),
    ] {
        let text = with("enum Size { S, M }", item);
        assert_one_fault(&text, following(&text, "match ", value), &[missing]);
    }
}

#[test]
fn a_list_of_a_length_that_no_case_takes() {
    for (item, missing) in [
        ("let a = match n { [] => 1 }", "`[_, ..]`"),
        ("let a = match n { [_, ..rest] => 1 }", "`[]`"),
        ("let a = match n { [] => 1, [_, _, ..rest] => 2 }", "`[_]`"),
        (
            "let a = match n { [] => 1, [_] => 2, [_, _] => 3 }",
            "`[_, _, _, ..]`",
        ),
    ] {
        let text = with("let n = [1]", item);
        assert_one_fault(&text, following(&text, "match ", "n"), &[missing]);
    }
}

#[test]
fn numbers_and_texts_without_a_case_for_the_rest() {
    for (text, value, missing) in [
        ("let a = match 1 { 1 => 1, 2 => 2 }", "1", "`_`"),
        (r#"let a = match "a" { "a" => 1 }"#, r#""a""#, "`_`"),
        ("let a = match true { true => 1 }", "true", "`false`"),
    ] {
        assert_one_fault(text, following(text, "match ", value), &[missing]);
    }
}

#[test]
fn a_value_whose_type_has_no_pattern_of_its_own() {
    for cases in [
        "match a { p => p.amount }",
        "match b { _ => 1 }",
        "match c { _ => 1 }",
        "match d { _ => 1 }",
        "match e { _ => 1 }",
        "match g { _ => 1 }",
        "match h { _ => 1 }",
    ] {
        let text = with(
            "struct Price { amount: Int }",
            &format!(
                "fn f(a: Price, b: Decimal, c: Secret, d: cafe24::Category, e: fn(Int) -> Int, g: Records, h: Later<Int>) -> Int {{ {cases} }}"
            ),
        );
        assert_no_fault(&[("main.pleand", &text)]);
    }
}

#[test]
fn a_value_inside_a_list_and_one_beside_it() {
    for (value, cases, missing) in [
        (
            "[Some(1)]",
            "[] => 1, [None] => 2, [_, _, ..rest] => 3",
            "`[Some(_)]`",
        ),
        (
            "([1], true)",
            "([], _) => 1, ([_, _, ..rest], _) => 2, (_, true) => 3",
            "`([_], false)`",
        ),
        (
            "(1, \"a\", true)",
            "(1, \"a\", true) => 1, (_, _, false) => 2",
            "`(_, _, true)`",
        ),
    ] {
        let text = format!("let a = match {value} {{ {cases} }}");
        assert_one_fault(&text, following(&text, "match ", value), &[missing]);
    }
}
