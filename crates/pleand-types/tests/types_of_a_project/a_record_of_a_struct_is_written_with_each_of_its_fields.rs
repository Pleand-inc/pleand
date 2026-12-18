use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn records_with_each_field_without_an_option_and_over_another_value() {
    let text = "struct Price { amount: Int, discount: Option<Int> }
struct Empty { }
let a = Price { amount: 1, discount: Some(1) }
let b = Price { amount: 1 }
let c = Price { amount: 2, ..a }
let d = Price { ..a }
let e = Empty { }";
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_field_that_is_left_out_and_one_that_the_type_does_not_have() {
    let given = "struct Price { amount: Int, tax: Int }";
    let left_out = with(given, "let a = Price { amount: 1 }");
    assert_one_fault(
        &left_out,
        following(&left_out, "let a = ", "Price"),
        &["`tax`"],
    );
    let not_there = with(given, "let a = Price { amount: 1, tax: 1, size: 1 }");
    assert_one_fault(
        &not_there,
        following(&not_there, "tax: 1, ", "size"),
        &["`Price` has no field `size`"],
    );
}

#[test]
fn two_fields_that_are_left_out() {
    let text = "struct Price { amount: Int, tax: Int }\nlet a = Price { }";
    assert_one_fault(
        text,
        following(text, "let a = ", "Price"),
        &["`amount`", "`tax`"],
    );
}

#[test]
fn a_value_of_another_type_after_two_points() {
    let text = "struct Price { amount: Int }
struct Cost { amount: Int }
let a = Cost { amount: 1 }
let b = Price { ..a }";
    assert_one_fault(text, following(text, "..", "a"), &["`Price`", "`Cost`"]);
}

#[test]
fn a_record_of_a_thing_over_another_thing() {
    let text = r#"let a = cafe24::Product { code: "A", name: "A", price: 1, stock: 1 }
let b = cafe24::Product { code: "B", ..a }"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_name_that_is_no_struct() {
    for (item, name, says) in [
        ("let a = Size { }", "Size", "`Size` has no fields"),
        ("let a = Text { }", "Text", "`Text` has no fields"),
    ] {
        let text = with("enum Size { S, M }", item);
        assert_one_fault(&text, following(&text, "let a = ", name), &[says]);
    }
}
