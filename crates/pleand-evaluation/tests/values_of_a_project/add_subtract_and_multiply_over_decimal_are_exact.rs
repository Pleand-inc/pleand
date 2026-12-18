use crate::helpers::{assert_faults, assert_values, following, MAIN};

const TOO_MANY_DIGITS: &str = "has more than 38 digits";

#[test]
fn results_that_a_binary_number_would_miss() {
    assert_values(
        "let a = 0.1 + 0.2 == 0.3\nlet b = 1.1 * 1.1\nlet c = 1.0 - 0.9\nlet d = 1.5\nlet e = -d",
        &[("a", "true"), ("b", "1.21"), ("c", "0.1"), ("e", "-1.5")],
    );
}

#[test]
fn products_of_38_and_of_39_digits() {
    let least = "0.0000000000000000001";
    let first = format!("let a = {least} * {least}");
    let last_place = format!("0.{}1", "0".repeat(37));
    assert_values(&first, &[("a", &last_place)]);
    let more = "1.0000000000000000001 * 1.0000000000000000001";
    let less = format!("{least} * 0.00000000000000000001");
    let text = format!("{first}\nlet b = {more}\nlet c = {less}");
    assert_faults(
        &[(MAIN, &text)],
        &[
            (
                MAIN,
                following(&text, "let b = ", more),
                &[TOO_MANY_DIGITS, &format!("`{more}`")],
            ),
            (
                MAIN,
                following(&text, "let c = ", &less),
                &[TOO_MANY_DIGITS, &format!("`{less}`")],
            ),
        ],
    );
}

#[test]
fn a_sum_and_a_difference_of_39_digits_and_zeros_that_are_not_counted() {
    let nines = "9".repeat(38);
    let kept = format!("let big = {nines}.0\nlet a = big - 1.0\nlet c = 0.50 * 0.20");
    let one_less = format!("{}8", "9".repeat(37));
    assert_values(&kept, &[("a", &one_less), ("c", "0.1")]);
    let text = format!("{kept}\nlet b = big + 1.0\nlet d = -big - 1.0");
    assert_faults(
        &[(MAIN, &text)],
        &[
            (
                MAIN,
                following(&text, "let b = ", "big + 1.0"),
                &[TOO_MANY_DIGITS, &format!("`{nines} + 1`")],
            ),
            (
                MAIN,
                following(&text, "let d = ", "-big - 1.0"),
                &[TOO_MANY_DIGITS, &format!("`-{nines} - 1`")],
            ),
        ],
    );
}
