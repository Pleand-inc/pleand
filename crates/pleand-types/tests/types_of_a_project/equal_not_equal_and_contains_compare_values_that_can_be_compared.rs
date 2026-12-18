use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn types_that_can_be_compared() {
    let text = r#"struct Price { amount: Int, discount: Option<Decimal> }
struct Branch { below: List<Branch> }
let a = Price { amount: 1 } == Price { amount: 2 }
let b = Branch { below: [] } != Branch { below: [] }
let c = cafe24::Category { name: "A" } == cafe24::Category { name: "B" }
let d = [(1, "a")].contains((1, "b"))"#;
    assert_no_fault(&[("main.pleand", text)]);
}

fn compared_between_rules(comparison: &str) -> String {
    with(
        "struct Rule { name: Text, apply: fn(Int) -> Int }",
        &format!(
            "fn f(a: Rule, b: Later<Int>, c: List<Secret>, d: Records) -> Bool {{ {comparison} }}"
        ),
    )
}

#[test]
fn types_that_cannot() {
    for (comparison, left, holds) in [
        ("a == a", "a", "a function"),
        ("b != b", "b", "`Later`"),
        ("c == c", "c", "`Secret`"),
        ("d == d", "d", "`Records`"),
        ("[a].contains(a)", "[a]", "a function"),
    ] {
        let text = compared_between_rules(comparison);
        assert_one_fault(
            &text,
            following(&text, "-> Bool { ", left),
            &["cannot be compared", holds],
        );
    }
}

#[test]
fn a_type_that_holds_such_a_value_deeper() {
    for (comparison, left) in [
        ("a == a", "a"),
        ("b == b", "b"),
        ("c == c", "c"),
        ("d == d", "d"),
    ] {
        let text = with(
            "enum Key { Open, Held(Secret) }\nstruct Door { keys: List<Key> }",
            &format!(
                "fn f(a: Option<Secret>, b: (Int, Secret), c: Key, d: Option<Door>) -> Bool {{ {comparison} }}"
            ),
        );
        assert_one_fault(
            &text,
            following(&text, "-> Bool { ", left),
            &["cannot be compared", "`Secret`"],
        );
    }
}

#[test]
fn two_values_of_different_types() {
    for (text, lead, value) in [
        (r#"let a = [1] == ["1"]"#, "== [", r#""1""#),
        (r#"let a = "1" != 1"#, "!= ", "1"),
        (r#"let a = [1].contains("1")"#, "(", r#""1""#),
    ] {
        assert_one_fault(text, following(text, lead, value), &["`Int`", "`Text`"]);
    }
}

#[test]
fn a_target_that_holds_a_secret() {
    let shop = r#"cafe24::Shop { mall: "a", app: secret("A") }"#;
    let text = format!("let shop = {shop}\nlet same = shop == shop");
    assert_one_fault(
        &text,
        following(&text, "let same = ", "shop"),
        &["cannot be compared", "`Secret`"],
    );
}
