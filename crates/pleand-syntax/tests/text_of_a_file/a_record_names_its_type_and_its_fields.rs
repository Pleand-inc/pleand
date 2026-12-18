use crate::helpers::{assert_fault, first, last, value_of};

#[test]
fn fields() {
    assert_eq!(
        value_of("let tops = Category { name: \"상의\" }", "tops"),
        "(record Category (name: (text \"상의\")))"
    );
    assert_eq!(
        value_of("let shop = cafe24::Shop { mall: \"test-mall\" }", "shop"),
        "(record cafe24::Shop (mall: (text \"test-mall\")))"
    );
}

#[test]
fn fields_over_another_record() {
    assert_eq!(
        value_of("let cheap = Price { amount: 8000, ..price }", "cheap"),
        "(record Price (amount: 8000) ..price)"
    );
}

#[test]
fn an_entry_after_the_record_that_it_is_over() {
    let text = "let cheap = Price { ..price, amount: 8000 }";
    assert_fault(text, first(text, "amount"), "is the last entry");
}

#[test]
fn a_field_without_a_value() {
    let text = "let tops = Category { name }";
    assert_fault(text, last(text, "}"), "expected `:`");
}
