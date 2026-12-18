use crate::helpers::{assert_fault_at, last, value_of};

#[test]
fn a_product_binds_tighter_than_a_sum_and_than_a_difference() {
    assert_eq!(value_of("let a = 1 + 2 * 3", "a"), "(+ 1 (* 2 3))");
    assert_eq!(value_of("let b = 1 - 2 * 3", "b"), "(- 1 (* 2 3))");
}

#[test]
fn a_sign_and_not_bind_tighter_than_a_product_and_than_a_comparison() {
    assert_eq!(value_of("let a = -2 * 3", "a"), "(* (negate 2) 3)");
    assert_eq!(value_of("let b = !c == d", "b"), "(== (not c) d)");
}

#[test]
fn a_sum_and_a_difference_bind_tighter_than_each_comparison() {
    for operator in ["==", "!=", "<", "<=", ">", ">="] {
        assert_eq!(
            value_of(&format!("let a = b + 1 {operator} c - 1"), "a"),
            format!("({operator} (+ b 1) (- c 1))")
        );
    }
}

#[test]
fn a_comparison_binds_tighter_than_and_and_and_tighter_than_or() {
    assert_eq!(
        value_of("let a = b || c && d == e", "a"),
        "(|| b (&& c (== d e)))"
    );
}

#[test]
fn each_operator_that_groups_from_the_left() {
    for operator in ["*", "+", "-", "&&", "||"] {
        assert_eq!(
            value_of(&format!("let a = b {operator} c {operator} d"), "a"),
            format!("({operator} ({operator} b c) d)")
        );
    }
}

#[test]
fn parentheses() {
    assert_eq!(value_of("let a = (1 + 2) * 3", "a"), "(* (+ 1 2) 3)");
}

#[test]
fn two_comparisons_in_a_row() {
    let text = "let a = 1 < 2 < 3";
    assert_fault_at(text, last(text, "<"));
}
