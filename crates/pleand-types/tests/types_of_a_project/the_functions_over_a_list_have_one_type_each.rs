use crate::helpers::{assert_no_fault, assert_one_fault, following, only, with};

#[test]
fn each_function_over_a_list() {
    let text = r#"let n = [1, 2]
let a: List<Text> = n.map(|x| "{x}")
let b: List<Int> = n.filter(|x| x > 1)
let c: List<Int> = n.flat_map(|x| [x, x])
let d: Decimal = n.fold(0.5, |sum, x| sum + 1.5)
let e: List<(Int, Text)> = n.zip(["a"])
let g: Bool = n.contains(1)
let h: Int = n.len()
let i: List<Int> = n.fold([], |all, x| [x])"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_function_that_gives_another_type() {
    for (item, lead, value, names) in [
        ("let a = n.filter(|x| x)", "|x| ", "x", ["`Bool`", "`Int`"]),
        (
            "let a = n.flat_map(|x| x)",
            "|x| ",
            "x",
            ["`List<_>`", "`Int`"],
        ),
        (
            r#"let a = n.fold(0, |sum, x| "{x}")"#,
            "|sum, x| ",
            r#""{x}""#,
            ["`Int`", "`Text`"],
        ),
    ] {
        let text = with("let n = [1, 2]", item);
        assert_one_fault(&text, following(&text, lead, value), &names);
    }
}

#[test]
fn an_argument_that_the_function_does_not_take() {
    let given = "let n = [1, 2]";
    for (item, lead, value, names) in [
        ("let a = n.map(1)", "map(", "1", ["`fn(Int) -> _`", "`Int`"]),
        ("let a = n.zip(1)", "zip(", "1", ["`List<_>`", "`Int`"]),
        (
            r#"let a = n.contains("1")"#,
            "contains(",
            r#""1""#,
            ["`Int`", "`Text`"],
        ),
    ] {
        let text = with(given, item);
        assert_one_fault(&text, following(&text, lead, value), &names);
    }
    let text = with(given, "let a = n.len(1)");
    assert_one_fault(
        &text,
        only(&text, "n.len(1)"),
        &["no parameter", "1 is given"],
    );
}

#[test]
fn a_parameter_that_a_function_over_a_list_makes_a_list() {
    let text = "let a: Int = { let count = |xs| xs.len(); count([1]) }";
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_name_that_is_no_function_over_a_list() {
    let text = "let a = [1].sort()";
    assert_one_fault(text, only(text, "sort"), &["a list has no function `sort`"]);
}

#[test]
fn a_value_that_is_no_list() {
    for (item, value, ty) in [
        (r#"let a = "a".len()"#, r#""a""#, "`Text`"),
        ("let a = rule.apply(1)", "rule", "`Rule`"),
    ] {
        let text = with(
            "struct Rule { apply: fn(Int) -> Int }\nlet rule = Rule { apply: |x| x }",
            item,
        );
        assert_one_fault(
            &text,
            following(&text, "let a = ", value),
            &[ty, "a function after a point is one over a list"],
        );
    }
}

#[test]
fn a_function_that_a_field_holds() {
    let text = "struct Rule { apply: fn(Int) -> Int }
let rule = Rule { apply: |x| x }
let a: Int = (rule.apply)(1)";
    assert_no_fault(&[("main.pleand", text)]);
}
