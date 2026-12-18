use crate::helpers::{assert_faults, assert_no_fault, first, last, nth};

#[test]
fn a_name_that_is_in_reach() {
    for (line, name, says) in [
        (
            "fn f(tops: Int) -> Int { 1 }",
            "tops",
            "the file gives `tops` on line 1 already",
        ),
        (
            "fn f() -> Int { let tops = 2; 3 }",
            "tops",
            "the file gives `tops` on line 1 already",
        ),
        (
            "let a = match b { [tops] => 1, _ => 2 }\nlet b = 1",
            "tops",
            "the file gives `tops` on line 1 already",
        ),
        (
            "let a = c.map(|tops| 1)\nlet c = [1]",
            "tops",
            "the file gives `tops` on line 1 already",
        ),
        (
            "fn f(x: Int) -> Int { let x = 1; x }",
            "x",
            "the file gives `x` on line 2 already",
        ),
        (
            "fn f() -> Int { let x = 1; let x = 2; x }",
            "x",
            "the file gives `x` on line 2 already",
        ),
        (
            "fn f(range: Int) -> Int { 1 }",
            "range",
            "`range` is a built-in name",
        ),
    ] {
        let text = format!("let tops = 1\n{line}");
        let at = if name == "x" {
            nth(&text, name, 2)
        } else {
            last(&text, name)
        };
        assert_faults(
            &[("main.pleand", &text)],
            &[("main.pleand", Some(at), says)],
        );
    }
}

#[test]
fn a_name_that_a_use_brings_in_a_function_and_an_item_that_stands_later() {
    let text = "fn f(tee: Int, g: Int, tops: Int) -> Int { 1 }\n\
        use catalog::tees::tee\n\
        fn g() -> Int { 1 }\n\
        let tops = 1";
    assert_faults(
        &[
            ("catalog/tees.pleand", "let tee = 1"),
            ("main.pleand", text),
        ],
        &[
            (
                "main.pleand",
                Some(first(text, "tee")),
                "the file gives `tee` on line 2 already",
            ),
            (
                "main.pleand",
                Some(first(text, "g")),
                "the file gives `g` on line 3 already",
            ),
            (
                "main.pleand",
                Some(first(text, "tops")),
                "the file gives `tops` on line 4 already",
            ),
        ],
    );
}

#[test]
fn one_name_twice_among_parameters_or_in_a_pattern() {
    for text in [
        "fn f(x: Int, x: Int) -> Int { 1 }",
        "let c = [1]\nlet a = c.fold(0, |x, x| 1)",
        "let c = (1, 2)\nlet a = match c { (x, x) => 1 }",
    ] {
        let line = if text.starts_with("fn") { 1 } else { 2 };
        assert_faults(
            &[("main.pleand", text)],
            &[(
                "main.pleand",
                Some(nth(text, "x", 2)),
                &format!("the file gives `x` on line {line} already"),
            )],
        );
    }
}

#[test]
fn one_name_in_two_places_that_do_not_reach_each_other() {
    assert_no_fault(&[(
        "main.pleand",
        "let c = [1]\n\
        fn f(x: Int) -> Int { x }\n\
        fn g(x: Int) -> Int { x }\n\
        let a = match c { [x] => x, [x, _] => x, _ => 0 }",
    )]);
}
