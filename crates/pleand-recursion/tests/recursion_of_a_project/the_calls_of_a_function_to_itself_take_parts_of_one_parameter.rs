#![cfg(test)]

use crate::helpers::{assert_faults, assert_no_fault, only};

fn over_two_lists(calls: &str) -> String {
    format!(
        "fn f(a: List<Int>, b: List<Int>) -> Int {{ match (a, b) {{ ([_, ..p], [_, ..q]) => {calls}, _ => 0 }} }}"
    )
}

#[test]
fn parts_of_two_parameters_in_turn() {
    let text = "fn f(a: List<Int>, b: List<Int>) -> Int { match a { [_, ..rest] => f(rest, [1, 2]), [] => match b { [_, ..more] => f([1, 2], more), [] => 0 } } }";
    assert_faults(
        text,
        &[only(text, "f([1, 2], more)")],
        &["`f`", "take parts of different parameters"],
    );
}

#[test]
fn the_third_call_of_four() {
    let text = over_two_lists("f(p, q) + f(p, b) + f(a, q) + f(p, [1])");
    assert_faults(
        &text,
        &[only(&text, "f(a, q)")],
        &["take parts of different parameters"],
    );
}

#[test]
fn one_parameter_that_each_call_gives_a_part() {
    assert_no_fault(&over_two_lists("f(p, q) + f([1], q)"));
}

#[test]
fn a_call_without_a_part_beside_calls_of_different_parameters() {
    let text = over_two_lists("f(p, b) + f(a, q) + f(a, b)");
    assert_faults(
        &text,
        &[only(&text, "f(a, b)")],
        &["gives no parameter a part"],
    );
}
