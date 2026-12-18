use crate::helpers::{
    after, assert_faults, assert_meaning, item, last, names, of_cafe24, part, variant,
};

const TEES: &str = "fn tee(size: Size) -> Int { 1 }\nstruct Price { amount: Int }\nenum Size { S }";

#[test]
fn each_form_of_a_path() {
    let main = "let a = catalog::tees::tee(catalog::tees::Size::S)\n\
        let b: catalog::tees::Price = catalog::tees::Price { amount: 1 }\n\
        let d = 1\n\
        let c: cafe24::Product = d\n\
        let f = 1\n\
        let e = match f { catalog::tees::Size::S => 1 }";
    let names = names(&[("catalog/tees.pleand", TEES), ("main.pleand", main)]);
    for (anchor, module, meaning) in [
        (
            "catalog::tees::tee",
            "catalog",
            item("catalog/tees.pleand", "tee"),
        ),
        (
            "(catalog::tees::Size::S",
            "catalog",
            variant("catalog/tees.pleand", "Size", "S"),
        ),
        (
            ": catalog::tees::Price",
            "catalog",
            item("catalog/tees.pleand", "Price"),
        ),
        (
            "= catalog::tees::Price",
            "catalog",
            item("catalog/tees.pleand", "Price"),
        ),
        ("cafe24::Product", "cafe24", of_cafe24("Product")),
        (
            "{ catalog::tees::Size::S",
            "catalog",
            variant("catalog/tees.pleand", "Size", "S"),
        ),
    ] {
        assert_meaning(
            &names,
            ("main.pleand", after(main, anchor, module)),
            &meaning,
        );
    }
}

#[test]
fn a_path_to_nothing() {
    for (text, at, says) in [
        (
            "let a = catalog::hats::hat",
            "catalog::hats",
            "the project holds no module `catalog::hats`",
        ),
        (
            "let a = catalog::tees::hat",
            "hat",
            "`catalog::tees` gives no name `hat`",
        ),
        (
            "let b = 1\nlet a: catalog::tees::Hat = b",
            "Hat",
            "`catalog::tees` gives no name `Hat`",
        ),
        (
            "let a = catalog::tees::Size::XL",
            "XL",
            "`Size` has no variant `XL`",
        ),
        (
            "let b = 1\nlet a: cafe24::Order = b",
            "Order",
            "`cafe24` gives no name `Order`",
        ),
    ] {
        assert_faults(
            &[
                ("catalog/tees.pleand", "enum Size { S }"),
                ("main.pleand", text),
            ],
            &[("main.pleand", Some(part(text, at)), says)],
        );
    }
}

#[test]
fn a_path_to_a_name_that_the_module_brings_in() {
    let text = "let b = 1\nlet a: catalog::tees::Product = b";
    assert_faults(
        &[
            ("catalog/tees.pleand", "use cafe24::Product"),
            ("main.pleand", text),
        ],
        &[(
            "main.pleand",
            Some(last(text, "Product")),
            "`catalog::tees` gives no name `Product`",
        )],
    );
}

#[test]
fn a_path_in_the_wrong_place() {
    for (line, path, says) in [
        (
            "let a = catalog::tees::Price",
            "catalog::tees::Price",
            "`catalog::tees::Price` is a type, and a value was expected",
        ),
        (
            "let a: catalog::tees::tee = b",
            "catalog::tees::tee",
            "no type `catalog::tees::tee` is in reach",
        ),
        (
            "let a: catalog::tees::Size::S = b",
            "catalog::tees::Size::S",
            "no type `catalog::tees::Size::S` is in reach",
        ),
        (
            "let a = match b { catalog::tees::tee => 1, _ => 2 }",
            "catalog::tees::tee",
            "a pattern names a variant, and `catalog::tees::tee` is none",
        ),
        (
            "let a = match b { catalog::tees::Price => 1, _ => 2 }",
            "catalog::tees::Price",
            "a pattern names a variant, and `catalog::tees::Price` is none",
        ),
    ] {
        let text = format!("let b = 1\n{line}");
        assert_faults(
            &[("catalog/tees.pleand", TEES), ("main.pleand", &text)],
            &[("main.pleand", Some(part(&text, path)), says)],
        );
    }
}

#[test]
fn a_path_of_another_form() {
    for path in ["catalog::Size::s", "Catalog::Tees::Size::S", "Size::s"] {
        let text = format!("let a = {path}");
        assert_faults(
            &[("main.pleand", &text)],
            &[(
                "main.pleand",
                Some(part(&text, path)),
                "a path is modules and a value, modules and a type, modules, an enum and a variant, or an enum and a variant",
            )],
        );
    }
}

#[test]
fn a_path_to_the_files_own_module() {
    let text =
        "enum Size { S }\nfn tee(size: Size) -> Int { 1 }\nlet tees = [catalog::tees::tee(S)]";
    assert_faults(
        &[("catalog/tees.pleand", text)],
        &[(
            "catalog/tees.pleand",
            Some(part(text, "catalog::tees")),
            "a file names the names of its own module `catalog::tees` without a path",
        )],
    );
}
