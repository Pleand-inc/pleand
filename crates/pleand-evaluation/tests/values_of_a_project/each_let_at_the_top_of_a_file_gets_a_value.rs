use crate::helpers::{assert_one_fault, assert_values_of, only, MAIN};

#[test]
fn a_let_that_nothing_uses() {
    let text = "let a = div(1, 0)";
    assert_one_fault(text, only(text, "div(1, 0)"), &[]);
}

#[test]
fn a_value_that_stands_after_its_use_and_one_of_another_file() {
    assert_values_of(
        &[
            (MAIN, "let a = b + catalog::prices::base\nlet b = 1"),
            ("catalog/prices.pleand", "let base = 2"),
        ],
        &[("a", "3")],
    );
}
