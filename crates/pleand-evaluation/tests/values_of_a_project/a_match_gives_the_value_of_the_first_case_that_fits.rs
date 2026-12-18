use crate::helpers::assert_values;

#[test]
fn each_kind_of_pattern() {
    assert_values(
        r#"enum Shipping { Free, Fixed(Int) }
fn f(n: Int) -> Text { match n { 1 => "one", -1 => "less", _ => "more" } }
fn g(s: Shipping) -> Int { match s { Free => 0, Fixed(n) => n } }
fn h(p: (Text, Bool)) -> Int { match p { ("a", true) => 1, ("a", _) => 2, (_, held) => if held { 3 } else { 4 } } }
let a = [1, -1, 5].map(f)
let b = [Free, Fixed(7)].map(g)
let c = [("a", true), ("a", false), ("b", true), ("b", false)].map(h)"#,
        &[
            ("a", r#"["one", "less", "more"]"#),
            ("b", "[0, 7]"),
            ("c", "[1, 2, 3, 4]"),
        ],
    );
}

#[test]
fn lists() {
    assert_values(
        "fn f(n: List<Int>) -> List<Int> { match n { [] => [0], [one] => [one, one], [one, two] => [two, one], [_, ..rest] => rest } }
let a = [[], [1], [1, 2], [1, 2, 3]].map(f)",
        &[("a", "[[0], [1, 1], [2, 1], [2, 3]]")],
    );
}

#[test]
fn two_cases_that_fit() {
    assert_values(
        r#"let a = match (1, 2) { (1, _) => "first", (_, 2) => "second", _ => "none" }"#,
        &[("a", r#""first""#)],
    );
}
