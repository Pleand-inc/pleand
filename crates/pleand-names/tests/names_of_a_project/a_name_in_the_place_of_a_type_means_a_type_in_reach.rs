use crate::helpers::{assert_faults, assert_meaning, item, last, names, nth, of_cafe24, words};

#[test]
fn each_kind_of_type() {
    let text = "use cafe24::Product\n\
        struct Price { amount: Int, size: Size }\n\
        enum Size { S, Both(Size, Price) }\n\
        fn f(p: Product, q: List<Price>) -> fn(Size) -> (Price, Text) { g }\n\
        let g = 1\n\
        let a = Price { amount: 1, size: S }";
    let names = names(&[("main.pleand", text)]);
    assert_meaning(
        &names,
        ("main.pleand", last(text, "Product")),
        &of_cafe24("Product"),
    );
    for (name, count) in [("Price", 4), ("Size", 3)] {
        let uses: Vec<_> = words(text, name)
            .into_iter()
            .filter(|span| {
                !text
                    .get(..span.start)
                    .is_some_and(|before| before.ends_with("struct ") || before.ends_with("enum "))
            })
            .collect();
        assert_eq!(uses.len(), count);
        for at in uses {
            assert_meaning(&names, ("main.pleand", at), &item("main.pleand", name));
        }
    }
}

#[test]
fn a_name_that_is_no_type_in_reach() {
    for (line, name, count) in [
        ("let a: Colour = 1", "Colour", 1),
        ("let a: int = 1", "int", 1),
        ("let a: S = 1", "S", 2),
        ("let b = 1\nlet a: List<Colour> = b", "Colour", 1),
        ("struct Price { amount: Money }", "Money", 1),
        ("let a = Colour { red: 1 }", "Colour", 1),
        ("let a = size { s: 1 }", "size", 2),
    ] {
        let text = format!("enum Size {{ S }}\nlet size = 1\n{line}");
        assert_faults(
            &[("main.pleand", &text)],
            &[(
                "main.pleand",
                Some(nth(&text, name, count)),
                &format!("no type `{name}` is in reach"),
            )],
        );
    }
}

#[test]
fn a_built_in_variant_is_no_type() {
    let text = "let a: None = 1";
    assert_faults(
        &[("main.pleand", text)],
        &[(
            "main.pleand",
            Some(last(text, "None")),
            "no type `None` is in reach",
        )],
    );
}
