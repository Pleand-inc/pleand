use crate::helpers::{assert_fault, first, items_of, tree_of};

#[test]
fn an_empty_file() {
    assert_eq!(items_of(""), Vec::<String>::new());
}

#[test]
fn a_word_that_starts_no_item() {
    let text = "tops = 1";
    assert_fault(
        text,
        first(text, "tops"),
        "an item starts with `use`, `let`, `fn`, `struct`, `enum`, `manage` or `environment`",
    );
}

#[test]
fn a_let_that_runs_over_two_lines() {
    assert_eq!(
        items_of("let a = f\n(1, 2)\nlet b = 3"),
        ["(let a = (call f 1 2))", "(let b = 3)"]
    );
}

#[test]
fn each_item_spans_from_its_first_word_to_its_last() {
    let items = [
        "use a::b",
        "let c = 1",
        "fn d() -> Int { 1 }",
        "struct E { f: Int }",
        "enum G { H }",
        "manage shop { tops }",
        "environment develop { shop: s }",
    ];
    let text = items.join("\n  ");
    let spans: Vec<_> = tree_of(&text)
        .items
        .iter()
        .map(pleand_syntax::Item::span)
        .collect();
    let expected: Vec<_> = items.iter().map(|item| first(&text, item)).collect();
    assert_eq!(spans, expected);
}
