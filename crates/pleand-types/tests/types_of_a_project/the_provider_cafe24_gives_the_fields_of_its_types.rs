use crate::helpers::{assert_no_fault, assert_one_fault, following, only};

#[test]
fn each_field_that_is_written() {
    let text = r#"let a = cafe24::Category { name: "A" }
let b = cafe24::Product { code: "B", name: "B", price: 1 }
let c = cafe24::Product { code: "C", name: "C", price: 1, category: a, stock: 2 }
let d = cafe24::Shop { mall: "test-mall", app: secret("APP") }
let e: Later<Int> = a.number
let g: Later<Int> = b.number"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_required_field_that_is_left_out() {
    for (text, ty, field) in [
        ("let a = cafe24::Category { }", "cafe24::Category", "`name`"),
        (
            r#"let a = cafe24::Product { name: "A", price: 1 }"#,
            "cafe24::Product",
            "`code`",
        ),
        (
            r#"let a = cafe24::Product { code: "A", price: 1 }"#,
            "cafe24::Product",
            "`name`",
        ),
        (
            r#"let a = cafe24::Product { code: "A", name: "A" }"#,
            "cafe24::Product",
            "`price`",
        ),
        (
            r#"let a = cafe24::Shop { app: secret("APP") }"#,
            "cafe24::Shop",
            "`mall`",
        ),
        (
            r#"let a = cafe24::Shop { mall: "test-mall" }"#,
            "cafe24::Shop",
            "`app`",
        ),
    ] {
        assert_one_fault(text, following(text, "let a = ", ty), &[field]);
    }
}

#[test]
fn an_assigned_field_that_is_written() {
    for text in [
        r#"let a = cafe24::Category { name: "A", number: 1 }"#,
        r#"let a = cafe24::Product { code: "A", name: "A", price: 1, number: 1 }"#,
    ] {
        assert_one_fault(
            text,
            only(text, "number"),
            &["the service assigns `number`"],
        );
    }
}
