use crate::helpers::{assert_one_fault, assert_values, only};

#[test]
fn a_division_that_is_kept_from_zero() {
    assert_values(
        "let n = 0
let a = if n == 0 { 0 } else { div(1, n) }
let b = match n { 0 => 0, m => div(1, m) }
let c = n != 0 && div(1, n) > 0
let d = n == 0 || div(1, n) > 0",
        &[("a", "0"), ("b", "0"), ("c", "false"), ("d", "true")],
    );
}

#[test]
fn each_pair_of_sides() {
    assert_values(
        "let a = [true && true, true && false, false && true, false || true, true || false, false || false, !true, !false]
let b = if false { 1 } else if true { 2 } else { 3 }",
        &[
            ("a", "[true, false, false, true, true, false, false, true]"),
            ("b", "2"),
        ],
    );
}

#[test]
fn a_line_of_a_block_that_nothing_uses() {
    let text = "let a = { let b = div(1, 0); 1 }";
    assert_one_fault(text, only(text, "div(1, 0)"), &[]);
}

#[test]
fn a_part_that_nothing_reads() {
    for value in [
        "one(div(1, 0))",
        "[1, div(1, 0)].len()",
        "match (1, div(1, 0)) { (n, _) => n }",
        "Pair { one: 1, two: div(1, 0) }.one",
    ] {
        let text = format!(
            "struct Pair {{ one: Int, two: Int }}\nfn one(n: Int) -> Int {{ 1 }}\nlet a = {value}"
        );
        assert_one_fault(&text, only(&text, "div(1, 0)"), &[]);
    }
}
