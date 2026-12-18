use crate::helpers::{assert_no_fault, assert_one_fault, following};

#[test]
fn each_built_in_function() {
    let text = r#"let a: Int = div(7, 2) + rem(7, 2)
let b: Decimal = round(1.25, 1)
let c: List<Int> = range(1, 4)
let d: Secret = secret("A")
let e: Records = postgres(d)"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_value_of_another_type() {
    for (text, lead, argument, names) in [
        ("let a = div(1.5, 2)", "div(", "1.5", ["`Int`", "`Decimal`"]),
        ("let a = rem(7, 1.5)", "7, ", "1.5", ["`Int`", "`Decimal`"]),
        ("let a = round(1, 1)", "round(", "1", ["`Decimal`", "`Int`"]),
        (
            r#"let a = range(1, "2")"#,
            "1, ",
            r#""2""#,
            ["`Int`", "`Text`"],
        ),
        ("let a = secret(1)", "secret(", "1", ["`Text`", "`Int`"]),
        (
            r#"let a = postgres("A")"#,
            "postgres(",
            r#""A""#,
            ["`Secret`", "`Text`"],
        ),
    ] {
        assert_one_fault(text, following(text, lead, argument), &names);
    }
}
