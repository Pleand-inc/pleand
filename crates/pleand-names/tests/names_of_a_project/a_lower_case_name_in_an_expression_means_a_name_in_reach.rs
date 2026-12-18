use pleand_names::{BuiltIn, BuiltInFunction, Meaning};
use pleand_syntax::printed;

use crate::helpers::{
    after, assert_faults, assert_meaning, assert_no_fault, faults, first, item, last, names, nth,
};

#[test]
fn a_name_that_is_not_in_reach_is_printed_at_its_line_and_its_column() {
    let text = "let a = 1\nlet b = missing";
    let found = faults(&[("main.pleand", text)]);
    let printed: Vec<String> = found
        .iter()
        .map(|fault| printed(fault, "main.pleand", text.as_bytes()))
        .collect();
    assert_eq!(
        printed,
        ["error: no name `missing` is in reach\n --> main.pleand:2:9\nlet b = missing\n        ^^^^^^^\n"]
    );
}

#[test]
fn each_kind_of_name_in_reach() {
    let text = "use catalog::tees::tee\n\
        let total = sum(prices)\n\
        let prices = [1, 2]\n\
        fn sum(list: List<Int>) -> Int { let base = 0; match list { [] => base, \
        [first, ..rest] => first + list.fold(base, |so_far, price| so_far + price + range(0, 1).len()) } }\n\
        let basic = tee(total)";
    let names = names(&[
        ("catalog/tees.pleand", "fn tee(n: Int) -> Int { n }"),
        ("main.pleand", text),
    ]);
    for (at, meaning) in [
        (last(text, "tee"), item("catalog/tees.pleand", "tee")),
        (first(text, "sum"), item("main.pleand", "sum")),
        (first(text, "prices"), item("main.pleand", "prices")),
        (
            after(text, "match", "list"),
            Meaning::Parameter {
                at: first(text, "list").start,
            },
        ),
        (
            after(text, "=>", "base"),
            Meaning::Line {
                at: first(text, "base").start,
            },
        ),
        (
            after(text, "=> first", "first"),
            Meaning::NameOfAPattern {
                at: first(text, "first").start,
            },
        ),
        (
            last(text, "so_far"),
            Meaning::Parameter {
                at: first(text, "so_far").start,
            },
        ),
        (
            last(text, "price"),
            Meaning::Parameter {
                at: first(text, "price").start,
            },
        ),
        (
            first(text, "range"),
            Meaning::BuiltIn(BuiltIn::Function(BuiltInFunction::Range)),
        ),
    ] {
        assert_meaning(&names, ("main.pleand", at), &meaning);
    }
}

#[test]
fn a_name_in_a_text_and_a_name_alone_in_a_manage_block() {
    let text = "let tops = 1\nlet label = \"top {tops} {hats}\"\nmanage shop { tops, hats }";
    assert_faults(
        &[("main.pleand", text)],
        &[
            (
                "main.pleand",
                Some(first(text, "hats")),
                "no name `hats` is in reach",
            ),
            (
                "main.pleand",
                Some(last(text, "hats")),
                "no name `hats` is in reach",
            ),
        ],
    );
}

#[test]
fn a_name_after_two_points() {
    let text = "struct Price { amount: Int }\n\
        let price = Price { amount: 1 }\n\
        let a = Price { amount: 2, ..gone }\n\
        manage shop { ..lost }";
    assert_faults(
        &[("main.pleand", text)],
        &[
            (
                "main.pleand",
                Some(first(text, "gone")),
                "no name `gone` is in reach",
            ),
            (
                "main.pleand",
                Some(first(text, "lost")),
                "no name `lost` is in reach",
            ),
        ],
    );
}

#[test]
fn a_name_that_this_spec_does_not_look_up() {
    assert_no_fault(&[
        (
            "main.pleand",
            "struct Price { amount: Int }\n\
            let price = Price { cost: 1 }\n\
            let a = price.number\n\
            let b = [1].size()",
        ),
        ("project.pleand", "environment develop { anything: 1 }"),
    ]);
}

#[test]
fn a_name_that_is_not_in_reach() {
    for (text, name, count) in [
        ("let a = missing", "missing", 1),
        ("fn f() -> Int { let a = b; let b = 1; a }", "b", 1),
        ("fn f() -> Int { let a = a; a }", "a", 2),
        ("fn f(x: Int) -> Int { 1 }\nlet a = x", "x", 2),
        ("let a = { let b = 1; b } + b", "b", 3),
        (
            "let c = 1\nlet a = match c { [first] => 1, _ => first }",
            "first",
            2,
        ),
        ("let c = 1\nlet a = c.map(|x| 1) + x", "x", 2),
    ] {
        assert_faults(
            &[("main.pleand", text)],
            &[(
                "main.pleand",
                Some(nth(text, name, count)),
                &format!("no name `{name}` is in reach"),
            )],
        );
    }
}
