use crate::helpers::{
    assert_no_fault, assert_one_fault, assert_the_fault_says, assert_values, lines, only, state_of,
    MAIN,
};

const TOO_MANY_VALUES: &str = "holds more than 10,000,000 values";

const TOTAL: &str = "fn total(n: List<Int>) -> Int { match n { [] => 0, [first, ..rest] => first + total(rest) } }\n";

fn assert_too_many_values(text: &str) {
    assert_the_fault_says(text, TOO_MANY_VALUES);
}

#[test]
fn a_list_that_no_computer_holds() {
    let range = "range(1, 9000000000000000000)";
    let text = format!("let a = {range}.len()\nlet z = div(1, 0)");
    assert_one_fault(&text, only(&text, range), &[TOO_MANY_VALUES]);
}

#[test]
fn a_text_and_a_list_that_double_with_each_line() {
    assert_too_many_values(&lines("let a0 = \"ab\"", |number, before| {
        format!("let a{number} = \"{{a{before}}}{{a{before}}}\"")
    }));
    assert_too_many_values(&lines("let a0 = [1, 1]", |number, before| {
        format!("let a{number} = [a{before}, a{before}].flat_map(|x| x)")
    }));
}

#[test]
fn each_kind_of_value_that_holds_another() {
    let project = |value: &str| {
        format!(
            "struct Price {{ amount: Int }}\nenum Shipping {{ Free, Fixed(Int) }}\nlet a = range(0, 4000000).map(|n| {value})"
        )
    };
    assert_no_fault(&[(MAIN, &project("n"))]);
    for value in [
        "(n, 1)",
        "Price { amount: n }",
        "Fixed(n)",
        r#""{n}""#,
        "{ let more: fn(Int) -> Int = |m| m + n; more }",
    ] {
        assert_too_many_values(&project(value));
    }
}

#[test]
fn values_that_nothing_needs_any_more() {
    assert_too_many_values("let a = range(0, 4000).map(|n| range(0, 4000).len())");
}

#[test]
fn two_recursions_of_1_000_000_calls_one_after_the_other() {
    assert_values(
        &format!("{TOTAL}let a = total(range(0, 1000000))\nlet b = total(range(0, 1000000))"),
        &[("a", "499999500000"), ("b", "499999500000")],
    );
}

#[test]
fn a_recursion_of_5_000_000_calls() {
    assert_too_many_values(&format!("{TOTAL}let a = total(range(0, 5000000))"));
}

#[test]
fn ten_thousand_things() {
    let state = state_of(&[(
        MAIN,
        r#"let tops = cafe24::Category { name: "A" }
fn tee(n: Int) -> cafe24::Product { cafe24::Product { code: "TEE-{n}", name: "티셔츠 {n}", price: 9000, category: tops } }
manage shop { tops, ..range(0, 10000).map(|n| ("tee_{n}", tee(n))) }"#,
    )]);
    let counts: Vec<(&str, usize)> = state
        .blocks
        .iter()
        .map(|block| (block.name.as_str(), block.entries.len()))
        .collect();
    assert_eq!(counts, [("shop", 10_001)]);
}
