use crate::helpers::{assert_no_fault, assert_values, MAIN};

#[test]
fn a_function_that_nothing_calls() {
    assert_no_fault(&[(
        MAIN,
        "fn f(n: Int) -> Int { div(n, 0) }\nlet g: fn(Int) -> Int = |n| div(n, 0)",
    )]);
}

#[test]
fn two_calls_with_other_arguments() {
    assert_values(
        "fn f(n: Int, m: Int) -> Int { n - m }
let g: fn(Int, Int) -> Int = |n, m| n - m
let a = [f(5, 3), f(3, 5), g(5, 3), g(3, 5)]",
        &[("a", "[2, -2, 2, -2]")],
    );
}
