use crate::helpers::{assert_fault, first, last, span, tree_of};

#[test]
fn a_comma_after_the_last_entry_of_each_kind() {
    for text in [
        "let a = Price { amount: 1, }",
        "let a = Price { amount: 1, ..price, }",
        "struct Price { amount: Int, }",
        "enum Size { S, M, }",
        "let a = match b { _ => 1, }",
        "fn f(a: Int,) -> Int { a }",
        "let a = f(1, 2,)",
        "let a = b.f(1,)",
        "let sizes = [S, M, L,]",
        "let a = (1, 2,)",
        "use a::{B, C,}",
        "manage shop { tops, ..tees, }",
        "environment develop { a: 1, }",
        "let a = match b { Fixed(c,) => c }",
        "let a = match b { (c, d,) => c }",
        "let a = match b { [c, d,] => c }",
        "let a = match b { [first, ..rest,] => first }",
        "let a: List<Int,> = b",
        "let a: (Int, Text,) = b",
        "let a: fn(Int,) -> Int = b",
        "enum Shipping { Fixed(Int,) }",
        "let a = |sum, price,| sum",
    ] {
        let comma = text.rfind(',').unwrap();
        let mut without = text.to_owned();
        without.replace_range(comma..=comma, " ");
        assert_eq!(tree_of(text), tree_of(&without), "{text}");
    }
}

#[test]
fn two_entries_without_a_comma() {
    for (text, second, close) in [
        ("let sizes = [S M]", "M", "]"),
        ("let a = Price { amount: 1 discount: 2 }", "discount", "}"),
        (
            "struct Price { amount: Int discount: Int }",
            "discount",
            "}",
        ),
        ("enum Size { S M }", "M", "}"),
        ("let a = match b { _ => 1 _ => 2 }", "_", "}"),
        ("fn f(a: Int b: Int) -> Int { a }", "b", ")"),
        ("let a = f(1 2)", "2", ")"),
        ("let a = b.f(1 2)", "2", ")"),
        ("let a = (1, 2 3)", "3", ")"),
        ("use a::{B C}", "C", "}"),
        ("manage shop { tops shirt }", "shirt", "}"),
        ("environment develop { a: 1 b: 2 }", "b", "}"),
        ("let a = match b { [c d] => c }", "d", "]"),
        ("let a = match b { (c, d e) => c }", "e", ")"),
        ("let a = match b { Fixed(c d) => c }", "d", ")"),
        ("let a: List<Int Text> = b", "Text", ">"),
        ("let a: (Int, Text Int) = b", "Int", ")"),
        ("enum Shipping { Fixed(Int Int) }", "Int", ")"),
        ("let a = |sum price| sum", "price", "|"),
    ] {
        assert_fault(
            text,
            last(text, second),
            &format!("expected `,` or `{close}`"),
        );
    }
}

#[test]
fn two_commas_in_a_row() {
    let text = "let sizes = [S,, M]";
    let second = first(text, ",,").start + 1;
    assert_fault(text, span(second, second + 1), "");
}
