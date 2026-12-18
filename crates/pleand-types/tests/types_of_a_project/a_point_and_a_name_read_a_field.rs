use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn each_kind_of_field() {
    let text = r#"struct Price { amount: Int, discount: Option<Int> }
let price = Price { amount: 1 }
let shirt = cafe24::Product { code: "A", name: "A", price: 1, stock: 1 }
let a: Int = price.amount
let b: Option<Int> = price.discount
let c: Text = shirt.name
let d: Option<Int> = shirt.stock
let e: Option<cafe24::Category> = shirt.category
let g: Later<Int> = shirt.number"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_field_that_the_type_does_not_have() {
    for (item, field, says) in [
        ("let a = price.size", "size", "`Price` has no field `size`"),
        (
            "let a = (1, 2).first",
            "first",
            "`(Int, Int)` has no field `first`",
        ),
        (
            r#"let a = "a".length"#,
            "length",
            "`Text` has no field `length`",
        ),
    ] {
        let text = with(
            "struct Price { amount: Int }\nlet price = Price { amount: 1 }",
            item,
        );
        assert_one_fault(&text, following(&text, ".", field), &[says]);
    }
}

#[test]
fn a_field_of_a_parameter() {
    let text = "struct Price { amount: Int }
let a = [Price { amount: 1 }].map(|p| p.amount)
let b: fn(Price) -> Int = |p| p.amount
let c = { let read = |p| p.amount; read(Price { amount: 1 }) }";
    assert_one_fault(
        text,
        following(text, "let read = |p| ", "p"),
        &["`p` is not known", "to be written"],
    );
}
