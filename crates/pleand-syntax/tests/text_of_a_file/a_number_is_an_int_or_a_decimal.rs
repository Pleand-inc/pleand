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
fn a_decimal_number_of_38_and_of_39_digits() {
    let ones = |count: usize| "1".repeat(count);
    let nines = |count: usize| "9".repeat(count);
    for number in [
        format!("1.{}", ones(37)),
        format!("0.{}", ones(38)),
        format!("{}.0", nines(38)),
        format!("001.{}00", ones(37)),
    ] {
        assert_eq!(
            value_tree(&format!("let long = {number}"), "long").kind,
            ExprKind::Decimal(number)
        );
    }
    for number in [
        format!("1.{}", ones(38)),
        format!("0.{}", ones(39)),
        format!("{}.0", nines(39)),
        format!("1{}.0", "0".repeat(38)),
        format!("0.{}1", "0".repeat(38)),
    ] {
        let text = format!("let long = {number}");
        let place = first(&text, &number);
        assert_fault_at(&text, place);
        assert_fault(&text, place, "a `Decimal` holds 38 digits at most");
    }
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
