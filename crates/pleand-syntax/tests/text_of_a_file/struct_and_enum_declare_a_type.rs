use crate::helpers::{assert_fault, first, items_of};

#[test]
fn a_struct() {
    assert_eq!(
        items_of("struct Price { amount: Int, discount: Option<Int> }"),
        ["(struct Price (amount: Int) (discount: Option<Int>))"]
    );
}

#[test]
fn a_struct_without_a_field() {
    assert_eq!(items_of("struct Marker { }"), ["(struct Marker)"]);
}

#[test]
fn an_enum_whose_variants_hold_nothing_one_value_or_two() {
    assert_eq!(
        items_of("enum Shipping { Free, Fixed(Int), Tiered(Int, Int) }"),
        ["(enum Shipping Free (Fixed Int) (Tiered Int Int))"]
    );
}

#[test]
fn a_part_that_is_missing() {
    for (text, at, says) in [
        ("struct { amount: Int }", "{", "expected a name"),
        ("enum { Free }", "{", "expected a name"),
        ("struct Price { amount }", "}", "expected `:` and a type"),
        ("enum Shipping { }", "}", "expected a variant"),
        ("enum Shipping { Fixed() }", ")", "expected a type"),
    ] {
        assert_fault(text, first(text, at), says);
    }
}
