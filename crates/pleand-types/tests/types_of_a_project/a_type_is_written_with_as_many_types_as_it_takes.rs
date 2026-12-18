use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

const GIVEN: &str = "enum Size { S, M }\nstruct Price { amount: Int }";

#[test]
fn each_type_with_its_count() {
    let text = with(
        GIVEN,
        "fn f(a: List<Int>, b: Option<Size>, c: Later<Int>, d: Price, e: cafe24::Product, g: (Text, Decimal), h: fn(Int) -> Bool) -> Int { 1 }",
    );
    assert_no_fault(&[("main.pleand", &text)]);
}

#[test]
fn another_count() {
    for (ty, takes) in [
        ("List", "takes 1 type "),
        ("Option<Int, Int>", "takes 1 type "),
        ("Later", "takes 1 type "),
        ("Text<Int>", "takes no type "),
        ("Int<Int>", "takes no type "),
        ("Decimal<Int>", "takes no type "),
        ("Bool<Int>", "takes no type "),
        ("Secret<Int>", "takes no type "),
        ("Records<Int>", "takes no type "),
        ("OnDrift<Int>", "takes no type "),
        ("Price<Int>", "takes no type "),
        ("Size<Int>", "takes no type "),
        ("cafe24::Product<Int>", "takes no type "),
    ] {
        let text = with(GIVEN, &format!("fn f(a: {ty}) -> Int {{ 1 }}"));
        assert_one_fault(&text, following(&text, "fn f(a: ", ty), &[takes]);
    }
}
