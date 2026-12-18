use crate::helpers::{assert_faults, last};

#[test]
fn two_items_of_one_name() {
    for (text, name) in [
        ("let tee = 1\nlet tee = 2", "tee"),
        ("let tee = 1\nfn tee() -> Int { 2 }", "tee"),
        ("struct Size { }\nenum Size { S }", "Size"),
    ] {
        assert_faults(
            &[("main.pleand", text)],
            &[(
                "main.pleand",
                Some(last(text, name)),
                &format!("the file gives `{name}` on line 1 already"),
            )],
        );
    }
}

#[test]
fn a_name_that_is_brought_in_twice_or_brought_in_and_given() {
    for text in [
        "use catalog::tees::{tee, tee}",
        "use catalog::tees::tee\nuse catalog::hats::tee",
        "use catalog::tees::tee\nlet tee = 1",
    ] {
        assert_faults(
            &[
                ("catalog/hats.pleand", "let tee = 1"),
                ("catalog/tees.pleand", "let tee = 1"),
                ("main.pleand", text),
            ],
            &[(
                "main.pleand",
                Some(last(text, "tee")),
                "the file gives `tee` on line 1 already",
            )],
        );
    }
}

#[test]
fn a_built_in_name_that_is_given_again() {
    for (text, name) in [
        ("let range = 1", "range"),
        ("fn secret() -> Int { 1 }", "secret"),
        ("struct Text { }", "Text"),
        ("enum Option { No }", "Option"),
    ] {
        assert_faults(
            &[("main.pleand", text)],
            &[(
                "main.pleand",
                Some(last(text, name)),
                &format!("`{name}` is a built-in name"),
            )],
        );
    }
    let text = "use catalog::tees::div";
    assert_faults(
        &[
            ("catalog/tees.pleand", "let tee = 1"),
            ("main.pleand", text),
        ],
        &[
            (
                "main.pleand",
                Some(last(text, "div")),
                "`catalog::tees` gives no name `div`",
            ),
            (
                "main.pleand",
                Some(last(text, "div")),
                "`div` is a built-in name",
            ),
        ],
    );
}
