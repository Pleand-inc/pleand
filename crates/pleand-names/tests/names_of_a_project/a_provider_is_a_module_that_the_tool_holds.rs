use crate::helpers::{assert_faults, assert_meaning, first, names, of_cafe24, part};

#[test]
fn the_types_of_a_provider() {
    let text = "use cafe24::{Category, Product}\nlet shop = cafe24::Shop { mall: \"test-mall\" }";
    let names = names(&[("main.pleand", text)]);
    for (at, ty) in [
        (first(text, "Category"), "Category"),
        (first(text, "Product"), "Product"),
        (part(text, "cafe24::Shop"), "Shop"),
    ] {
        assert_meaning(&names, ("main.pleand", at), &of_cafe24(ty));
    }
}

#[test]
fn a_name_that_the_provider_does_not_give_and_a_provider_that_the_tool_does_not_hold() {
    for (text, word, says) in [
        (
            "let b = 1\nlet a: cafe24::Order = b",
            "Order",
            "`cafe24` gives no name `Order`",
        ),
        (
            "let a = cafe24::product",
            "product",
            "`cafe24` gives no name `product`",
        ),
        (
            "use naver::Product",
            "naver",
            "the project holds no module `naver`",
        ),
    ] {
        assert_faults(
            &[("main.pleand", text)],
            &[("main.pleand", Some(first(text, word)), says)],
        );
    }
}
