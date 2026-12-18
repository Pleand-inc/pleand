use pleand_syntax::ExprKind;

use crate::helpers::{assert_fault, assert_fault_at, end_of, first, value_of, value_tree};

#[test]
fn a_whole_number() {
    assert_eq!(
        value_tree("let price = 12000", "price").kind,
        ExprKind::Int(12000)
    );
}

#[test]
fn a_decimal_number() {
    assert_eq!(
        value_tree("let rate = 9.90", "rate").kind,
        ExprKind::Decimal("9.90".to_owned())
    );
}

#[test]
fn a_whole_number_beyond_64_bits() {
    let text = "let big = 9223372036854775808";
    assert_fault_at(text, first(text, "9223372036854775808"));
}

#[test]
fn a_point_without_digits_after_it() {
    let text = "let rate = 9.";
    assert_fault(text, end_of(text), "digits were expected after the point");
}

#[test]
fn a_number_after_minus() {
    assert_eq!(value_of("let debt = -5", "debt"), "(negate 5)");
}
