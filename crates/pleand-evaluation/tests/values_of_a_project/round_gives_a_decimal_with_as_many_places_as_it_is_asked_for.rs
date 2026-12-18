use crate::helpers::{assert_one_fault, assert_values, only};

#[test]
fn halves_and_places() {
    assert_values(
        "let a = [round(2.345, 2), round(2.5, 0), round(-2.5, 0), round(2.4, 0), round(1.5, 3), round(1.5, 100)]",
        &[("a", "[2.35, 3, -3, 2, 1.5, 1.5]")],
    );
}

#[test]
fn places_below_zero() {
    let text = "let a = round(12345.0, -2)";
    assert_one_fault(
        text,
        only(text, "round(12345.0, -2)"),
        &["`round` takes 0 places or more", "-2"],
    );
}
