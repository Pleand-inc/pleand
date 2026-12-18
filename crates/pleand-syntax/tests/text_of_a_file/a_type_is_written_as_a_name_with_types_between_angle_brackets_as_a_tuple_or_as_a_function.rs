use crate::helpers::{assert_fault, first, items_of, span};

#[test]
fn each_form_of_a_type() {
    assert_eq!(
        items_of(
            "let a: List<(Text, cafe24::Product)> = b\n\
             let f: fn(Size) -> Option<Int> = g\n\
             let h: fn() -> Int = base"
        ),
        [
            "(let a: List<(Text, cafe24::Product)> = b)",
            "(let f: fn(Size) -> Option<Int> = g)",
            "(let h: fn() -> Int = base)",
        ]
    );
}

#[test]
fn one_type_between_parentheses() {
    let text = "let a: (Int) = 1";
    assert_fault(
        text,
        span(first(text, "(").start, first(text, ")").end),
        "a tuple holds two types or more",
    );
}
