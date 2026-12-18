use pleand_syntax::ExprKind;

use crate::helpers::{assert_fault, first, span, value_tree};
use crate::shapes;

fn case_text(pattern: &str) -> String {
    format!("let a = match b {{ {pattern} => 0 }}")
}

#[test]
fn each_form() {
    let patterns = [
        "_",
        "amount",
        "1",
        "-1",
        "\"free\"",
        "true",
        "false",
        "Free",
        "Fixed(amount)",
        "Shipping::Free",
        "Shipping::Fixed(amount)",
        "(first, _)",
        "[]",
        "[one, two]",
        "[first, ..rest]",
    ];
    let cases = patterns.map(|pattern| format!("{pattern} => 0")).join(", ");
    let ExprKind::Match(choice) = value_tree(&format!("let a = match b {{ {cases} }}"), "a").kind
    else {
        panic!("the value is no match");
    };
    let read: Vec<String> = choice
        .cases
        .iter()
        .map(|case| shapes::pattern(&case.pattern))
        .collect();
    assert_eq!(
        read,
        [
            "_",
            "amount",
            "1",
            "-1",
            "\"free\"",
            "true",
            "false",
            "Free",
            "(Fixed amount)",
            "Shipping::Free",
            "(Shipping::Fixed amount)",
            "(tuple first _)",
            "[]",
            "[one two]",
            "[first ..rest]",
        ]
    );
}

#[test]
fn a_text_with_an_expression_as_a_pattern() {
    let text = case_text("\"TEE-{size}\"");
    let brace = first(&text, "{size").start;
    assert_fault(&text, span(brace, brace + 1), "");
}

#[test]
fn one_pattern_between_parentheses() {
    let text = case_text("(first)");
    assert_fault(
        &text,
        first(&text, "(first)"),
        "a tuple holds two patterns or more",
    );
}

#[test]
fn the_rest_of_a_list_before_its_end() {
    let text = case_text("[..rest, last]");
    assert_fault(&text, first(&text, "last"), "is the last entry");
}

#[test]
fn the_rest_of_a_list_without_a_name() {
    let text = case_text("[first, ..]");
    let bracket = first(&text, "..]").start + 2;
    assert_fault(
        &text,
        span(bracket, bracket + 1),
        "expected a name after `..`",
    );
}
