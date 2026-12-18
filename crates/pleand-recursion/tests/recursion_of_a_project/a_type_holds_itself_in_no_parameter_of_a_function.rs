#![cfg(test)]

use crate::helpers::{assert_faults, assert_no_fault, following};

const NOT_IN_A_PARAMETER: &str = "a type does not hold itself in a parameter of a function";

#[test]
fn a_type_that_takes_itself() {
    for text in [
        "enum Loop { Again(fn(Loop) -> Int) }",
        "struct Loop { next: fn(Loop) -> Int }",
    ] {
        assert_faults(
            text,
            &[following(text, "fn(", "Loop")],
            &["`Loop`", NOT_IN_A_PARAMETER],
        );
    }
}

#[test]
fn through_another_type() {
    let text = "struct One { two: Option<Two> }\nstruct Two { next: fn(One) -> Int }";
    assert_faults(
        text,
        &[following(text, "fn(", "One")],
        &["`One`", NOT_IN_A_PARAMETER],
    );
}

#[test]
fn deeper_in_the_parameters() {
    for (text, lead) in [
        (
            "struct Loop { next: fn(Int, List<(Loop, Int)>) -> Int }",
            "List<(",
        ),
        ("struct Loop { next: fn(fn(Loop) -> Int) -> Int }", "fn(fn("),
        (
            "struct Loop { next: Option<fn() -> fn(Loop) -> Int> }",
            "-> fn(",
        ),
    ] {
        assert_faults(
            text,
            &[following(text, lead, "Loop")],
            &[NOT_IN_A_PARAMETER],
        );
    }
}

#[test]
fn two_places() {
    let text = "struct Loop { one: fn(Loop) -> Int, two: fn(Loop) -> Int }";
    assert_faults(
        text,
        &[
            following(text, "one: fn(", "Loop"),
            following(text, "two: fn(", "Loop"),
        ],
        &[NOT_IN_A_PARAMETER],
    );
}

#[test]
fn a_type_that_holds_itself_and_takes_another() {
    assert_no_fault(
        "struct Price { amount: Int }\nstruct Branch { price: Price, children: List<Branch>, fits: fn(Price) -> Bool }",
    );
}

#[test]
fn in_the_result_of_a_function_and_a_type_that_does_not_hold_itself() {
    assert_no_fault(
        "enum Step { Done, More(fn() -> Step) }\nstruct Price { amount: Int }\nstruct Rule { fits: fn(Price) -> Bool }",
    );
}
