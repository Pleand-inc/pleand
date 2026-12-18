use crate::helpers::{assert_fault, end_of, first, items_of, last};

#[test]
fn without_a_type() {
    assert_eq!(items_of("let price = 9000"), ["(let price = 9000)"]);
}

#[test]
fn with_a_type() {
    assert_eq!(
        items_of("let price: Int = 9000"),
        ["(let price: Int = 9000)"]
    );
}

#[test]
fn a_part_that_is_missing() {
    let without_a_name = "let = 9000";
    assert_fault(
        without_a_name,
        first(without_a_name, "="),
        "expected a name",
    );
    let without_a_type = "let price: = 9000";
    assert_fault(without_a_type, last(without_a_type, "="), "expected a type");
    let without_equals = "let price";
    assert_fault(without_equals, end_of(without_equals), "expected `=`");
    let without_a_value = "let price =";
    assert_fault(
        without_a_value,
        end_of(without_a_value),
        "expected an expression",
    );
}
