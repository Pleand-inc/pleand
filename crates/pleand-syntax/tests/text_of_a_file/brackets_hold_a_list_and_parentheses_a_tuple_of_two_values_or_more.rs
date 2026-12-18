use crate::helpers::{assert_fault, first, value_of};

#[test]
fn a_list_an_empty_list_and_a_tuple() {
    assert_eq!(value_of("let sizes = [S, M, L]", "sizes"), "[S M L]");
    assert_eq!(value_of("let none = []", "none"), "[]");
    assert_eq!(
        value_of("let pair = (\"tee_S\", 1)", "pair"),
        "(tuple (text \"tee_S\") 1)"
    );
}

#[test]
fn parentheses_without_a_value_and_with_one_value_and_a_comma() {
    for text in ["let a = ()", "let a = (1,)"] {
        assert_fault(text, first(text, ")"), "expected an expression");
    }
}
