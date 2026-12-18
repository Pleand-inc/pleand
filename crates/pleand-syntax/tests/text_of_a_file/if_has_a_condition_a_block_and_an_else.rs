use crate::helpers::{assert_fault, end_of, first, value_of};

#[test]
fn two_sides() {
    assert_eq!(
        value_of("let a = if size == L { 10000 } else { 9000 }", "a"),
        "(if (== size L) {10000} {9000})"
    );
}

#[test]
fn a_chain() {
    assert_eq!(
        value_of("let a = if b { 1 } else if c { 2 } else { 3 }", "a"),
        "(if b {1} (if c {2} {3}))"
    );
}

#[test]
fn a_part_that_is_missing() {
    let without_a_condition = "let a = if else { 2 }";
    assert_fault(
        without_a_condition,
        first(without_a_condition, "else"),
        "expected an expression",
    );
    let without_a_block = "let a = if b else { 2 }";
    assert_fault(
        without_a_block,
        first(without_a_block, "else"),
        "expected a block",
    );
    let without_else = "let a = if b { 1 }";
    assert_fault(without_else, end_of(without_else), "expected `else`");
    let without_an_else_side = "let a = if b { 1 } else 2";
    assert_fault(
        without_an_else_side,
        first(without_an_else_side, "2"),
        "expected a block or `if`",
    );
}
