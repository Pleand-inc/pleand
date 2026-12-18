use crate::helpers::{assert_faults, assert_no_fault, nth};

#[test]
fn each_kind_of_name_that_is_given_twice() {
    for (text, name) in [
        ("struct Price { amount: Int, amount: Int }", "amount"),
        ("enum Size { S, S }", "S"),
        (
            "let a = Price { amount: 1, amount: 2 }\nstruct Price { amount: Int }",
            "amount",
        ),
        (
            "manage shop { tops, tops: shirt }\nlet tops = 1\nlet shirt = 1",
            "tops",
        ),
        (
            "environment develop { on_drift: Fail, on_drift: Ignore }",
            "on_drift",
        ),
        ("manage shop { }\nmanage shop { }", "shop"),
        (
            "environment develop { }\nenvironment develop { }",
            "develop",
        ),
    ] {
        assert_faults(
            &[("main.pleand", text)],
            &[(
                "main.pleand",
                Some(nth(text, name, 2)),
                &format!("the file gives `{name}` on line 1 already"),
            )],
        );
    }
}

#[test]
fn one_name_in_two_declarations() {
    assert_no_fault(&[(
        "main.pleand",
        "struct Price { amount: Int }\nstruct Fee { amount: Int }\nenum Size { S }\nenum Speed { S }",
    )]);
}
