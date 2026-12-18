use pleand_syntax::{ExprKind, TextPart};

use crate::helpers::{assert_fault, assert_fault_at, first, last, span, value_of, value_tree};

#[test]
fn characters_outside_ascii_and_each_escape() {
    assert_eq!(
        value_tree(r#"let name = "기본 \"셔츠\" \{A\} \\\n""#, "name").kind,
        ExprKind::Text(vec![TextPart::Chars("기본 \"셔츠\" {A} \\\n".to_owned())])
    );
}

#[test]
fn an_expression_inside_a_text() {
    assert_eq!(
        value_of("let code = \"TEE-{size}\"", "code"),
        "(text \"TEE-\" {size})"
    );
}

#[test]
fn a_text_that_is_not_closed_on_its_line() {
    let text = "let name = \"기본\n셔츠\"";
    assert_fault(text, first(text, "\""), "the text is not closed");
}

#[test]
fn an_unknown_escape() {
    let text = r#"let name = "a\qb""#;
    assert_fault_at(text, first(text, r"\q"));
}

#[test]
fn a_text_inside_an_expression_of_a_text() {
    let text = r#"let code = "TEE-{pick("S")}""#;
    let inner = first(text, "(\"").start + 1;
    assert_fault(
        text,
        span(inner, inner + 1),
        "an expression inside a text holds no text",
    );
}

#[test]
fn an_expression_inside_a_text_that_holds_braces() {
    assert_eq!(
        value_of("let a = \"{ Price { a: { 1 } }.a }!\"", "a"),
        "(text {(field (record Price (a: {1})) a)} \"!\")"
    );
}

#[test]
fn two_values_inside_the_braces_of_a_text() {
    let text = "let a = \"{b c}\"";
    assert_fault(text, first(text, "c"), "expected `}`");
}

#[test]
fn a_backslash_at_the_end_of_the_line() {
    let text = "let name = \"a\\\nb\"";
    assert_fault(text, first(text, "\""), "the text is not closed");
}

#[test]
fn a_closing_brace_alone() {
    let text = "let code = \"TEE-}\"";
    assert_fault(text, last(text, "}"), "`\\}` writes the character");
}
