use crate::helpers::{assert_one_fault, assert_values, following};

const LEAST: &str = "let least = -9223372036854775807 - 1\nlet a = ";

#[test]
fn results_that_fit() {
    assert_values(
        "let a = 2 + 3 * 4 - 1\nlet b = 7\nlet c = -b\nlet d = -9223372036854775807 - 1",
        &[("a", "13"), ("c", "-7"), ("d", "-9223372036854775808")],
    );
}

#[test]
fn results_that_do_not() {
    for (value, operation) in [
        ("9223372036854775807 + 1", "`9223372036854775807 + 1`"),
        ("least - 1", "`-9223372036854775808 - 1`"),
        ("9223372036854775807 * 2", "`9223372036854775807 * 2`"),
        ("-least", "`-(-9223372036854775808)`"),
    ] {
        let text = format!("{LEAST}{value}");
        assert_one_fault(
            &text,
            following(&text, "let a = ", value),
            &["leaves the 64 bits of an `Int`", operation],
        );
    }
}
