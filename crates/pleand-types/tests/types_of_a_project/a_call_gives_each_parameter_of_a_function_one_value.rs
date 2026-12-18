use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn calls_of_each_kind_of_function() {
    let text = r#"enum Shipping { Free, Fixed(Int) }
fn twice(n: Int) -> Int { n * 2 }
let a: Shipping = Fixed(twice(1))
let b: List<Shipping> = [1, 2].map(Fixed)
let c: List<Int> = [1].map(twice)
let d: List<Secret> = ["A"].map(secret)
let e: Shipping = Free
let g: List<Option<Int>> = [1].map(Some)
let h: Int = { let add = |x, y| x + y; add(1, 2) }"#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn another_count_of_arguments() {
    let given = "enum Shipping { Free, Fixed(Int) }\nfn add(a: Int, b: Int) -> Int { a + b }";
    for (item, lead, value, counts) in [
        (
            "let c = add(1)",
            "= ",
            "add(1)",
            ["2 parameters", "1 is given"],
        ),
        (
            "let c = add(1, 2, 3)",
            "= ",
            "add(1, 2, 3)",
            ["2 parameters", "3 are given"],
        ),
        (
            "let c = Fixed()",
            "= ",
            "Fixed()",
            ["1 parameter,", "none is given"],
        ),
        (
            "let c: fn(Int) -> Int = |x, y| x",
            "= ",
            "|x, y| x",
            ["1 parameter,", "2 parameters"],
        ),
    ] {
        let text = with(given, item);
        assert_one_fault(&text, following(&text, lead, value), &counts);
    }
}

#[test]
fn a_value_that_is_no_function() {
    for (item, value, ty) in [
        ("let a = 1(2)", "1", "`Int`"),
        ("let a = S()", "S", "`Size`"),
        (r#"let a = "a"(1)"#, r#""a""#, "`Text`"),
    ] {
        let text = with("enum Size { S, M }", item);
        assert_one_fault(
            &text,
            following(&text, "let a = ", value),
            &[ty, "is no function"],
        );
    }
}

#[test]
fn a_variant_without_its_values() {
    let text = "enum Shipping { Free, Fixed(Int) }\nlet a: Shipping = Fixed";
    assert_one_fault(
        text,
        following(text, "let a: Shipping = ", "Fixed"),
        &["`Shipping`", "`fn(Int) -> Shipping`"],
    );
}
