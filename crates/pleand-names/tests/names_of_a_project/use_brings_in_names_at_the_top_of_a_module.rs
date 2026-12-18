use pleand_syntax::read;

use crate::helpers::{after, assert_faults, assert_meaning, first, item, names, part};

#[test]
fn names_of_a_file() {
    let tees = "fn tee() -> Int { 1 }\nlet tees = 1\nstruct Price { }\nenum Size { S }";
    let main = "use catalog::tees::{tee, tees, Price}\nuse catalog::tees::Size";
    let names = names(&[("catalog/tees.pleand", tees), ("main.pleand", main)]);
    for name in ["tee", "tees", "Price", "Size"] {
        assert_meaning(
            &names,
            ("main.pleand", after(main, "{", name)),
            &item("catalog/tees.pleand", name),
        );
    }
}

#[test]
fn a_module_that_the_project_does_not_hold() {
    let text = "use catalog::hats::hat";
    assert_faults(
        &[("main.pleand", text)],
        &[(
            "main.pleand",
            Some(part(text, "catalog::hats")),
            "the project holds no module `catalog::hats`",
        )],
    );
}

#[test]
fn a_name_that_the_module_does_not_give() {
    for (text, word, says) in [
        (
            "use catalog::tees::hat",
            "hat",
            "`catalog::tees` gives no name `hat`",
        ),
        (
            "use cafe24::Order",
            "Order",
            "`cafe24` gives no name `Order`",
        ),
    ] {
        assert_faults(
            &[
                ("catalog/tees.pleand", "let tee = 1"),
                ("main.pleand", text),
            ],
            &[("main.pleand", Some(first(text, word)), says)],
        );
    }
}

#[test]
fn a_name_that_the_module_brings_in_itself_or_gives_below_its_top() {
    let tees = "use cafe24::Product\nfn tee() -> Int { let base = 1; base }";
    for (text, word) in [
        ("use catalog::tees::Product", "Product"),
        ("use catalog::tees::base", "base"),
    ] {
        assert_faults(
            &[("catalog/tees.pleand", tees), ("main.pleand", text)],
            &[(
                "main.pleand",
                Some(first(text, word)),
                &format!("`catalog::tees` gives no name `{word}`"),
            )],
        );
    }
}

#[test]
fn a_use_of_a_name_that_a_use_with_a_fault_names() {
    let text = "use catalog::hats::hat\nlet a = hat";
    assert_faults(
        &[("main.pleand", text)],
        &[(
            "main.pleand",
            Some(part(text, "catalog::hats")),
            "the project holds no module `catalog::hats`",
        )],
    );
}

#[test]
fn a_module_or_a_variant_in_the_place_of_a_name() {
    let text = "use catalog::tees";
    assert_faults(
        &[("catalog/tees.pleand", "let tee = 1"), ("main.pleand", text)],
        &[(
            "main.pleand",
            Some(first(text, "catalog")),
            "the project holds no module `catalog`: `catalog::tees` is a module, and a `use` brings in names of a module",
        )],
    );
}

#[test]
fn a_variant_in_the_place_of_a_name() {
    let variant = "use catalog::tees::Size::S";
    let fault = read(variant.as_bytes()).unwrap_err();
    assert_eq!(fault.span(), Some(first(variant, "Size")));
    assert!(fault
        .to_string()
        .contains("such a name starts with a lower-case letter"));
}

#[test]
fn a_name_of_the_files_own_module() {
    let text = "use catalog::tees::tee";
    assert_faults(
        &[("catalog/tees.pleand", text)],
        &[(
            "catalog/tees.pleand",
            Some(part(text, "catalog::tees")),
            "a file brings in no name of its own module `catalog::tees`",
        )],
    );
}
