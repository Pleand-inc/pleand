use crate::helpers::assert_values;

#[test]
fn an_optional_field() {
    assert_values(
        r#"let tee = cafe24::Product { code: "T", name: "T", price: 1, stock: 4 }
let a = (tee.price, tee.stock)
let b = cafe24::Product { stock: 0, ..tee }.category"#,
        &[("a", "(1, Some(4))"), ("b", "None")],
    );
}

#[test]
fn an_assigned_field() {
    assert_values(
        "let tops = cafe24::Category { name: \"상의\" }\nlet a = tops.number",
        &[("a", r#"number of cafe24::Category { name: "상의" }"#)],
    );
}
