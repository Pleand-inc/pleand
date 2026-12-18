#![cfg(test)]

use crate::helpers::{assert_faults, assert_no_fault, following};

const USED_WITHOUT_A_CALL: &str = "uses its own name without calling it";

#[test]
fn its_own_name_as_an_argument_and_in_a_let_line() {
    let text = "fn f(a: List<Int>) -> Int { a.map(|n| [n]).map(f).len() }";
    assert_faults(
        text,
        &[following(text, ".map(", "f")],
        &["`f`", USED_WITHOUT_A_CALL],
    );
    let text = "fn g(a: List<Int>) -> Int { let again = g; again(a) }";
    assert_faults(
        text,
        &[following(text, "again = ", "g")],
        &["`g`", USED_WITHOUT_A_CALL],
    );
}

#[test]
fn its_own_name_at_two_places() {
    let text = "fn f(a: List<Int>) -> Int { let one = f; let two = f; 1 }";
    assert_faults(
        text,
        &[
            following(text, "one = ", "f"),
            following(text, "two = ", "f"),
        ],
        &[USED_WITHOUT_A_CALL],
    );
}

#[test]
fn another_function_that_uses_the_name() {
    assert_no_fault("fn one(n: Int) -> Int { n }\nlet all = [1, 2].map(one)");
    assert_no_fault("fn one(n: Int) -> Int { n }\nfn all() -> List<Int> { [one(1)].map(one) }");
}
