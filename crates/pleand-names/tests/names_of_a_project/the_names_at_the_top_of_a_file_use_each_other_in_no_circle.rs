use crate::helpers::{assert_faults, assert_no_fault, first, nth};

#[test]
fn a_circle_stands_among_the_other_faults_of_its_file_in_the_order_of_their_places() {
    let text = "let a = b\nlet b = a\nlet c = missing";
    assert_faults(
        &[("Main.pleand", text)],
        &[
            ("Main.pleand", None, "`Main` is none"),
            (
                "Main.pleand",
                Some(first(text, "b")),
                "the names `a` and `b` use each other in a circle",
            ),
            (
                "Main.pleand",
                Some(first(text, "missing")),
                "no name `missing` is in reach",
            ),
        ],
    );
}

#[test]
fn a_let_that_uses_itself() {
    let text = "let a = a + 1";
    assert_faults(
        &[("main.pleand", text)],
        &[("main.pleand", Some(nth(text, "a", 2)), "`a` uses itself")],
    );
}

#[test]
fn names_that_use_each_other() {
    for (text, used, names) in [
        ("let a = b\nlet b = a", "b", "`a` and `b`"),
        (
            "let a = f(1)\nfn f(x: Int) -> Int { g(x) }\nfn g(x: Int) -> Int { a + x }",
            "f",
            "`a`, `f` and `g`",
        ),
        (
            "fn f(x: Int) -> Int { g(x) }\nfn g(x: Int) -> Int { f(x) }",
            "g",
            "`f` and `g`",
        ),
    ] {
        assert_faults(
            &[("main.pleand", text)],
            &[(
                "main.pleand",
                Some(first(text, used)),
                &format!("the names {names} use each other in a circle"),
            )],
        );
    }
}

#[test]
fn two_groups_and_an_item_that_names_two_items_of_its_group() {
    let text = "let a = one + c + b\nlet one = 1\nlet b = a\nlet c = b\nlet x = y\nlet y = x";
    assert_faults(
        &[("main.pleand", text)],
        &[
            (
                "main.pleand",
                Some(first(text, "c")),
                "the names `a`, `b` and `c` use each other in a circle",
            ),
            (
                "main.pleand",
                Some(first(text, "y")),
                "the names `x` and `y` use each other in a circle",
            ),
        ],
    );
}

#[test]
fn a_fn_that_uses_its_own_name() {
    assert_no_fault(&[(
        "main.pleand",
        "fn total(prices: List<Int>) -> Int { match prices { [] => 0, [first, ..rest] => first + total(rest) } }\n\
        fn forever(n: Int) -> Int { forever(n + 1) }",
    )]);
}
