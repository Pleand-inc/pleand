use crate::helpers::{assert_fault, first, last, value_of};

#[test]
fn two_cases() {
    assert_eq!(
        value_of(
            "let a = match shipping { Free => 0, Fixed(amount) => amount }",
            "a"
        ),
        "(match shipping (Free => 0) ((Fixed amount) => amount))"
    );
}

#[test]
fn a_part_that_is_missing() {
    for (text, at, says) in [
        (
            "let a = match => 0",
            first("let a = match => 0", "=>"),
            "expected an expression",
        ),
        (
            "let a = match shipping { }",
            last("let a = match shipping { }", "}"),
            "expected a pattern",
        ),
        (
            "let a = match shipping { Free 0 }",
            first("let a = match shipping { Free 0 }", "0"),
            "expected `=>`",
        ),
        (
            "let a = match shipping { Free => }",
            last("let a = match shipping { Free => }", "}"),
            "expected an expression",
        ),
    ] {
        assert_fault(text, at, says);
    }
}
