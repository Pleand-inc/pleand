use crate::helpers::{assert_fault, assert_fault_at, items_of, last, value_of};

#[test]
fn let_lines_one_with_a_type_and_a_value() {
    assert_eq!(
        items_of(
            "fn total(shipping: Shipping) -> Int { let base: Int = 9000; let extra = fee(shipping); base + extra }"
        ),
        ["(fn total (shipping: Shipping) -> Int {let base: Int = 9000; let extra = (call fee shipping); (+ base extra)})"]
    );
}

#[test]
fn a_block_as_a_value_and_as_the_expression_of_a_case() {
    assert_eq!(value_of("let a = { let b = 1; b }", "a"), "{let b = 1; b}");
    assert_eq!(
        value_of("let c = match shipping { Free => { 0 }, _ => 1 }", "c"),
        "(match shipping (Free => {0}) (_ => 1))"
    );
}

#[test]
fn a_let_line_without_a_semicolon() {
    let text = "fn total() -> Int { let base = 9000 base }";
    assert_fault_at(text, last(text, "base"));
}

#[test]
fn a_block_without_a_last_expression() {
    let text = "fn total() -> Int { let base = 9000; }";
    assert_fault(text, last(text, "}"), "expected an expression");
}
