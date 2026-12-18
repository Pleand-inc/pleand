use crate::helpers::{assert_fault, end_of, first, value_of};

#[test]
fn true_and_false_are_values() {
    assert_eq!(value_of("let a = [true, false]", "a"), "[true false]");
}

#[test]
fn a_field_named_with_an_upper_case_letter() {
    let text = "let a = shirt.Price";
    assert_fault(
        text,
        first(text, "Price"),
        "such a name starts with a lower-case letter",
    );
}

#[test]
fn a_call_a_field_and_a_function_over_a_value_in_a_row() {
    assert_eq!(
        value_of("let a = catalog::tees::tee(S).price", "a"),
        "(field (call catalog::tees::tee S) price)"
    );
    assert_eq!(
        value_of("let n = prices.filter(big).len()", "n"),
        "(method len (method filter prices big))"
    );
}

#[test]
fn not_and_minus_before_a_value_that_is_followed_by_a_call_or_a_field() {
    assert_eq!(
        value_of("let a = !sizes.contains(S)", "a"),
        "(not (method contains sizes S))"
    );
    assert_eq!(
        value_of("let b = -price.amount", "b"),
        "(negate (field price amount))"
    );
}

#[test]
fn a_point_without_a_name_after_it() {
    let text = "let a = shirt.";
    assert_fault(text, end_of(text), "expected a name after the point");
}
