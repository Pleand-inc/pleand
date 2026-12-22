use crate::helpers::{checked, faults, folder_of_the_test, lines, run, said, write, Run, PROJECT};

fn checked_with(test: &str, main: &str) -> Run {
    let folder = folder_of_the_test(test);
    write(
        &folder,
        &[("project.pleand", PROJECT), ("main.pleand", main)],
    );
    run(&folder, &["check"])
}

fn fault_at((line, before): (&str, &str), part: &str, message: &str) -> Run {
    let start = line.find(&format!("{before}{part}")).unwrap() + before.len();
    faults(&lines(&[
        &format!("error: {message}"),
        &format!(" --> main.pleand:1:{}", start + 1),
        line,
        &format!("{}{}", " ".repeat(start), "^".repeat(part.len())),
    ]))
}

#[test]
fn each_field_that_is_written() {
    let main = r#"let a = cafe24::Category { name: "A" }
let b = cafe24::Product { code: "B", name: "B", price: 1 }
let c = cafe24::Product { code: "C", name: "C", price: 1, category: a, stock: 2, display: true, selling: false }
let d = cafe24::Shop { mall: "test-mall", app: secret("APP") }
let e: Later<Int> = a.number
let g: Later<Int> = b.number
let h: List<Option<Bool>> = [c.display, c.selling]
"#;
    assert_eq!(
        checked_with("each_field_that_is_written", main),
        checked("2 files, which manage 0 things")
    );
}

#[test]
fn a_required_field_that_is_left_out() {
    for (ty, fields, left_out) in [
        ("Category", "", "name"),
        ("Product", r#"name: "A", price: 1"#, "code"),
        ("Product", r#"code: "A", price: 1"#, "name"),
        ("Product", r#"code: "A", name: "A""#, "price"),
        ("Shop", r#"app: secret("APP")"#, "mall"),
        ("Shop", r#"mall: "test-mall""#, "app"),
    ] {
        let main = format!("let a = cafe24::{ty} {{ {fields} }}");
        assert_eq!(
            checked_with("a_required_field_that_is_left_out", &main),
            fault_at(
                (&main, "let a = "),
                &format!("cafe24::{ty}"),
                &format!("`cafe24::{ty}` is written without `{left_out}`"),
            )
        );
    }
}

#[test]
fn an_assigned_field_that_is_written() {
    for (ty, fields) in [
        ("Category", r#"name: "A""#),
        ("Product", r#"code: "A", name: "A", price: 1"#),
    ] {
        let before = format!("let a = cafe24::{ty} {{ {fields}, ");
        assert_eq!(
            checked_with(
                "an_assigned_field_that_is_written",
                &format!("{before}number: 1 }}")
            ),
            fault_at(
                (&format!("{before}number: 1 }}"), &before),
                "number",
                "the service assigns `number`, and no file writes it",
            )
        );
    }
}

#[test]
fn a_display_or_a_sale_state_that_is_no_bool() {
    for (field, value, given) in [
        ("selling", r#""T""#, "Text"),
        ("display", "0", "Int"),
        ("selling", "Some(true)", "Option<Bool>"),
    ] {
        let main = format!(
            r#"let a = cafe24::Product {{ code: "A", name: "A", price: 1, {field}: {value} }}"#
        );
        assert_eq!(
            checked_with("a_display_or_a_sale_state_that_is_no_bool", &main),
            fault_at(
                (&main, &format!("{field}: ")),
                value,
                &format!("this place takes `Bool`, and the value is `{given}`"),
            )
        );
    }
}

#[test]
fn a_shop_as_a_target_and_a_category_and_a_product_as_things() {
    let folder = folder_of_the_test("a_shop_as_a_target_and_a_category_and_a_product_as_things");
    let project = r#"environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "test-mall", app: secret("APP") } }"#;
    let main = r#"manage shop { a: cafe24::Category { name: "A" }, b: cafe24::Product { code: "B", name: "B", price: 1 } }"#;
    write(
        &folder,
        &[("project.pleand", project), ("main.pleand", main)],
    );
    run(&folder, &["generate", "--name", "first"]);
    assert_eq!(
        run(&folder, &["check"]),
        said("checked 2 files, which manage 2 things, and 1 migration")
    );
}
