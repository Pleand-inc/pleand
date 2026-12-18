use crate::helpers::{assert_one_fault, assert_values, only};

const LEAST: &str = "let least = -9223372036854775807 - 1\n";

#[test]
fn each_pair_of_signs() {
    assert_values(
        "let a = [div(7, 2), div(-7, 2), div(7, -2), div(-7, -2)]
let b = [rem(7, 2), rem(-7, 2), rem(7, -2), rem(-7, -2)]",
        &[("a", "[3, -3, -3, 3]"), ("b", "[1, -1, 1, -1]")],
    );
}

#[test]
fn a_division_by_zero() {
    for call in ["div(7, 0)", "rem(7, 0)"] {
        let text = format!("let a = {call}");
        assert_one_fault(
            &text,
            only(&text, call),
            &["divides by zero", &format!("`{call}`")],
        );
    }
}

#[test]
fn the_least_int_and_1() {
    assert_values(&format!("{LEAST}let a = rem(least, -1)"), &[("a", "0")]);
    let text = format!("{LEAST}let a = rem(least, -1)\nlet b = div(least, -1)");
    assert_one_fault(
        &text,
        only(&text, "div(least, -1)"),
        &[
            "leaves the 64 bits of an `Int`",
            "`div(-9223372036854775808, -1)`",
        ],
    );
}
