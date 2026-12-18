use pleand_evaluation::{Limits, Problem, Value};
use pleand_syntax::Span;

use crate::helpers::{
    assert_one_fault, assert_the_fault_says, assert_values, evaluated_within, following, only,
    pairs_that_double, state_of, MAIN,
};

const TOO_MANY_STEPS: &str = "takes more than 1,000,000,000 steps";

const FEW_STEPS: Limits = Limits {
    steps: 100_000,
    ..Limits::OF_A_PROJECT
};

fn two_values_that_double() -> String {
    format!(
        "{}\n{}\nlet same = a60 == b60",
        pairs_that_double("a"),
        pairs_that_double("b")
    )
}

#[test]
fn a_comparison_that_doubles_with_each_line() {
    let text = two_values_that_double();
    assert_one_fault(&text, only(&text, "a60 == b60"), &[TOO_MANY_STEPS]);
}

#[test]
fn each_other_kind_of_work() {
    for value in [
        "twice(range(0, 60))",
        "many.map(|x| many.filter(|y| false).len())",
        "many.map(|x| many.contains(-1))",
        r#"{ let one = long("a"); let two = long("a"); many.map(|x| one == two) }"#,
    ] {
        let text = format!(
            r#"fn twice(n: List<Int>) -> Int {{ match n {{ [] => 1, [_, ..rest] => twice(rest) + twice(rest) }} }}
let many = range(0, 100000)
fn long(start: Text) -> Text {{ range(0, 20).fold(start, |all, x| "{{all}}{{all}}") }}
let a = {value}"#
        );
        assert_the_fault_says(&text, TOO_MANY_STEPS);
    }
}

#[test]
fn a_value_that_is_compared_with_itself() {
    let text = format!("{}\nlet same = a60 == a60", pairs_that_double("a"));
    assert_values(&text, &[("same", "true")]);
}

#[test]
fn one_project_twice() {
    let text = two_values_that_double();
    let found = || evaluated_within(FEW_STEPS, &[(MAIN, &text)]).unwrap_err();
    let first = found();
    assert_eq!(first[0].problem, Problem::MoreSteps(FEW_STEPS.steps));
    assert_eq!(first, found());
}

#[test]
fn three_thousand_values_that_are_each_looked_for_in_3_000() {
    let state = state_of(&[(
        MAIN,
        r#"let codes = range(0, 3000).map(|n| "TEE-{n}")
let found = codes.map(|code| codes.filter(|other| other == code).len())"#,
    )]);
    let Value::List(found) = state.lets[1].value else {
        panic!("{:?} is no list", state.lets[1]);
    };
    let counts = state.values.parts(found);
    assert_eq!(counts.len(), 3000);
    assert!(counts.iter().all(|count| *count == Value::Int(1)));
}

#[test]
fn a_fault_before_the_limit_and_one_after_it() {
    let text = format!(
        "let y = div(1, 0)\n{}\nlet z = div(2, 0)",
        two_values_that_double()
    );
    let places: Vec<Span> = evaluated_within(FEW_STEPS, &[(MAIN, &text)])
        .unwrap_err()
        .iter()
        .map(|fault| fault.span)
        .collect();
    assert_eq!(
        places,
        [
            following(&text, "let y = ", "div(1, 0)"),
            only(&text, "a60 == b60")
        ]
    );
}
