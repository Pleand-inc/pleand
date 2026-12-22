use crate::helpers::{checked, checked_with, fault_at, folder_of_the_test, run, said, write};

#[test]
fn each_field_of_a_store_and_of_a_product() {
    let main = r#"let a = naver::Store { account: "test-store", app: secret("APP") }
let b = naver::Product { code: "B", name: "B", price: 1 }
let c = naver::Product { code: "C", name: "C", price: 1, stock: 2, selling: false }
let d: Option<Bool> = c.selling
let e: Option<Int> = c.stock
let g: Later<Int> = b.number
"#;
    assert_eq!(
        checked_with("each_field_of_a_store_and_of_a_product", main),
        checked("2 files, which manage 0 things")
    );
}

#[test]
fn a_field_of_a_store_or_of_a_product_that_is_left_out() {
    for (ty, fields, left_out) in [
        ("Store", r#"app: secret("APP")"#, "account"),
        ("Store", r#"account: "test-store""#, "app"),
        ("Product", r#"name: "A", price: 1"#, "code"),
        ("Product", r#"code: "A", price: 1"#, "name"),
        ("Product", r#"code: "A", name: "A""#, "price"),
    ] {
        let main = format!("let a = naver::{ty} {{ {fields} }}");
        assert_eq!(
            checked_with("a_field_of_a_store_or_of_a_product_that_is_left_out", &main),
            fault_at(
                (&main, "let a = "),
                &format!("naver::{ty}"),
                &format!("`naver::{ty}` is written without `{left_out}`"),
            )
        );
    }
}

#[test]
fn the_number_of_a_product_that_is_written() {
    let before = r#"let a = naver::Product { code: "A", name: "A", price: 1, "#;
    let main = format!("{before}number: 1 }}");
    assert_eq!(
        checked_with("the_number_of_a_product_that_is_written", &main),
        fault_at(
            (&main, before),
            "number",
            "the service assigns `number`, and no file writes it",
        )
    );
}

#[test]
fn a_sale_state_that_is_no_bool() {
    for (value, given) in [(r#""SALE""#, "Text"), ("1", "Int")] {
        let main = format!(
            r#"let a = naver::Product {{ code: "A", name: "A", price: 1, selling: {value} }}"#
        );
        assert_eq!(
            checked_with("a_sale_state_that_is_no_bool", &main),
            fault_at(
                (&main, "selling: "),
                value,
                &format!("this place takes `Bool`, and the value is `{given}`"),
            )
        );
    }
}

#[test]
fn a_field_that_only_cafe24_gives() {
    let product = r#"code: "A", name: "A", price: 1"#;
    let store = r#"account: "test-store", app: secret("APP")"#;
    for (ty, fields, field, value) in [
        ("Product", product, "display", "true"),
        (
            "Product",
            product,
            "category",
            r#"cafe24::Category { name: "A" }"#,
        ),
        ("Store", store, "mall", r#""test-mall""#),
    ] {
        let before = format!("let a = naver::{ty} {{ {fields}, ");
        let main = format!("{before}{field}: {value} }}");
        assert_eq!(
            checked_with("a_field_that_only_cafe24_gives", &main),
            fault_at(
                (&main, &before),
                field,
                &format!("`naver::{ty}` has no field `{field}`"),
            )
        );
    }
}

#[test]
fn a_store_as_a_target_and_a_product_as_a_thing() {
    let folder = folder_of_the_test("a_store_as_a_target_and_a_product_as_a_thing");
    let project = r#"environment develop { records: postgres(secret("A")), store: naver::Store { account: "test-store", app: secret("APP") } }"#;
    let main = r#"manage store { a: naver::Product { code: "A", name: "A", price: 1 } }"#;
    write(
        &folder,
        &[("project.pleand", project), ("main.pleand", main)],
    );
    run(&folder, &["generate", "--name", "first"]);
    assert_eq!(
        run(&folder, &["check"]),
        said("checked 2 files, which manage 1 thing, and 1 migration")
    );
}
