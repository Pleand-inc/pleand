#![cfg(test)]

use crate::helpers::{assert_faults, assert_no_fault, following, only};

const GIVES_NO_PART: &str = "this call gives no parameter a part of what it holds";

#[test]
fn the_rest_of_a_list() {
    assert_no_fault(
        "fn total(prices: List<Int>) -> Int { match prices { [] => 0, [first, ..rest] => first + total(rest) } }",
    );
}

#[test]
fn one_parameter_of_two_gets_a_part() {
    assert_no_fault(
        "fn f(a: List<Int>, n: Int) -> Int { match a { [] => n, [_, ..rest] => f(rest, n + 1) } }",
    );
}

#[test]
fn a_number_that_changes_with_each_call() {
    for (text, call, name) in [
        (
            "fn forever(n: Int) -> Int { forever(n + 1) }",
            "forever(n + 1)",
            "`forever`",
        ),
        (
            "fn down(n: Int) -> Int { match n { 0 => 0, _ => down(n - 1) } }",
            "down(n - 1)",
            "`down`",
        ),
    ] {
        assert_faults(text, &[only(text, call)], &[name, GIVES_NO_PART]);
    }
}

#[test]
fn a_part_of_another_parameter() {
    let text =
        "fn f(a: List<Int>, b: List<Int>) -> Int { match a { [] => 0, [_, ..rest] => f(b, rest) } }";
    assert_faults(text, &[only(text, "f(b, rest)")], &[GIVES_NO_PART]);
}

#[test]
fn a_function_without_a_parameter() {
    let text = "fn f() -> Int { f() }";
    assert_faults(text, &[following(text, "Int { ", "f()")], &[GIVES_NO_PART]);
}

#[test]
fn two_calls_without_a_part() {
    let text = "fn f(n: Int) -> Int { f(n) + f(1) }";
    assert_faults(
        text,
        &[only(text, "f(n)"), only(text, "f(1)")],
        &[GIVES_NO_PART],
    );
}

#[test]
fn a_call_as_the_argument_of_another() {
    let text =
        "fn f(a: List<Int>) -> List<Int> { match a { [] => [], [_, ..rest] => f(f(rest)) } }";
    assert_faults(text, &[only(text, "f(f(rest))")], &[GIVES_NO_PART]);
}

#[test]
fn a_call_inside_a_function_between_pipes() {
    let with = |call: &str| {
        format!(
            "fn f(a: List<Int>) -> List<Int> {{ match a {{ [] => [], [_, ..rest] => [1, 2].flat_map(|n| {call}) }} }}"
        )
    };
    assert_no_fault(&with("f(rest)"));
    let text = with("f(a)");
    assert_faults(&text, &[only(&text, "f(a)")], &[GIVES_NO_PART]);
}

#[test]
fn a_call_in_each_other_place_of_a_body() {
    for body in [
        "let m = f(n); m",
        "let text = \"{f(n)}\"; 1",
        "if f(n) == 1 { 1 } else { 2 }",
        "if true { f(n) } else { 2 }",
        "if true { 1 } else { f(n) }",
        "match f(n) { _ => 1 }",
        "let price = Price { amount: f(n) }; 1",
        "-f(n)",
        "[f(n)].len()",
        "let pair = (f(n), 1); 1",
    ] {
        let text = format!("struct Price {{ amount: Int }}\nfn f(n: Int) -> Int {{ {body} }}");
        assert_faults(&text, &[only(&text, "f(n)")], &[GIVES_NO_PART]);
    }
}
