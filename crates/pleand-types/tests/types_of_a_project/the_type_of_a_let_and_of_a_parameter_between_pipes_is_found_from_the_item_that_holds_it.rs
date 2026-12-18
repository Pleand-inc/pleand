use crate::helpers::{assert_faults, assert_no_fault, assert_one_fault, following, only, with};

#[test]
fn a_value_without_a_written_type() {
    let text = r#"let total: Int = price
let price = 9000
let names: List<Text> = tens.map(|n| "{n}")
let tens = [10, 20]"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_value_of_another_file() {
    let text = "let a: Text = catalog::tees::count";
    assert_faults(
        &[
            ("catalog/tees.pleand", "let count = 3"),
            ("main.pleand", text),
        ],
        &[(
            "main.pleand",
            only(text, "catalog::tees::count"),
            &["`Text`", "`Int`"],
        )],
    );
}

#[test]
fn a_type_that_a_later_line_of_the_block_gives() {
    let text = "let a = { let same = |x| x; same(1) }";
    assert_no_fault(&[("main.pleand", text)]);
    let probed = with(text, "let probe: Records = a");
    assert_one_fault(
        &probed,
        following(&probed, "let probe: Records = ", "a"),
        &["`Records`", "`Int`"],
    );
}

#[test]
fn a_function_that_is_used_at_two_types() {
    let text = r#"let a = { let same = |x| x; let one = same(1); same("1") }"#;
    assert_one_fault(text, only(text, r#""1""#), &["`Int`", "`Text`"]);
}

#[test]
fn a_type_that_the_item_leaves_open() {
    for (text, lead, value, quoted) in [
        ("let a = []", "let a = ", "[]", "`[]`"),
        ("let a = None", "let a = ", "None", "`None`"),
        ("let a = [].len()", "let a = ", "[]", "`[]`"),
        ("let a = |x| x", "let a = |", "x", "`x`"),
    ] {
        assert_one_fault(
            text,
            following(text, lead, value),
            &[quoted, "is not known", "to be written"],
        );
    }
}

#[test]
fn a_type_that_only_another_item_would_give() {
    let text = "let sizes = []\nlet count = sizes.contains(1)";
    assert_one_fault(text, only(text, "[]"), &["`[]`", "is not known"]);
}

#[test]
fn an_open_type_that_is_written() {
    let text = "let a: List<Int> = []\nlet b: Option<Int> = None\nlet c: fn(Int) -> Int = |x| x";
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_written_type_that_reaches_a_function_inside_another_value() {
    for line in [
        "let a: Option<fn(Price) -> Int> = Some(|price| price.amount)",
        "let a: (fn(Price) -> Int, Int) = (|price| price.amount, 1)",
        "let a: List<fn(Price) -> Int> = [|price| price.amount]",
    ] {
        let text = with("struct Price { amount: Int }", line);
        assert_no_fault(&[("main.pleand", &text)]);
    }
}
