use crate::helpers::{assert_fault, end_of, first, items_of};

#[test]
fn a_function_of_one_parameter() {
    assert_eq!(
        items_of("fn fee(shipping: Shipping) -> Int { 0 }"),
        ["(fn fee (shipping: Shipping) -> Int {0})"]
    );
}

#[test]
fn a_function_without_a_parameter() {
    assert_eq!(
        items_of("fn base() -> Int { 9000 }"),
        ["(fn base () -> Int {9000})"]
    );
}

#[test]
fn a_part_that_is_missing() {
    let without_a_name = "fn (shipping: Shipping) -> Int { 0 }";
    assert_fault(
        without_a_name,
        first(without_a_name, "("),
        "expected a name",
    );
    let without_a_type = "fn fee(shipping) -> Int { 0 }";
    assert_fault(
        without_a_type,
        first(without_a_type, ")"),
        "expected `:` and a type",
    );
    let without_a_result = "fn fee(shipping: Shipping) { 0 }";
    assert_fault(
        without_a_result,
        first(without_a_result, "{"),
        "expected `->` and the type of the result",
    );
    let without_a_block = "fn fee(shipping: Shipping) -> Int";
    assert_fault(without_a_block, end_of(without_a_block), "expected a block");
}
