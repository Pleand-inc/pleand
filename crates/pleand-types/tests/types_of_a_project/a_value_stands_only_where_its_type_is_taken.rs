use crate::helpers::{assert_faults, assert_no_fault, assert_one_fault, following, only, with};

#[test]
fn each_place_that_takes_a_type() {
    let given = "enum Shipping { Free, Fixed(Int) }\nstruct Price { amount: Int }\nfn half(n: Int) -> Int { n }";
    for item in [
        r#"let a: Int = "1""#,
        r#"fn f() -> Int { "1" }"#,
        r#"let a = half("1")"#,
        r#"let a = Price { amount: "1" }"#,
        r#"let a = Fixed("1")"#,
        r#"let a = [1, "1"]"#,
    ] {
        let text = with(given, item);
        assert_one_fault(&text, only(&text, r#""1""#), &["`Int`", "`Text`"]);
    }
}

#[test]
fn a_list_whose_type_is_written() {
    let text = r#"let a: List<Int> = ["1", 1]"#;
    assert_one_fault(text, only(text, r#""1""#), &["`Int`", "`Text`"]);
}

#[test]
fn types_that_are_near_each_other() {
    let given = r#"let a = cafe24::Category { name: "A" }
let b = cafe24::Product { code: "B", name: "B", price: 1 }"#;
    for (item, lead, value, names) in [
        (
            "let c: Decimal = 1",
            "c: Decimal = ",
            "1",
            ["`Decimal`", "`Int`"],
        ),
        (
            "let c: Option<Int> = 1",
            "c: Option<Int> = ",
            "1",
            ["`Option<Int>`", "`Int`"],
        ),
        (
            "let c: List<Int> = [1.5]",
            "[",
            "1.5",
            ["`Int`", "`Decimal`"],
        ),
        (
            "let c: (Int, Int) = (1, 1, 1)",
            "= ",
            "(1, 1, 1)",
            ["`(Int, Int)`", "`(Int, Int, Int)`"],
        ),
        (
            "let c: cafe24::Category = b",
            "c: cafe24::Category = ",
            "b",
            ["`Category`", "`Product`"],
        ),
        (
            r#"let c = cafe24::Product { code: "C", name: "C", price: 1, category: b }"#,
            "category: ",
            "b",
            ["`Category`", "`Product`"],
        ),
    ] {
        let text = with(given, item);
        assert_one_fault(&text, following(&text, lead, value), &names);
    }
    assert_no_fault(&[("main.pleand", given)]);
}

#[test]
fn two_types_of_one_form() {
    let text = "struct Width { size: Int }\nstruct Height { size: Int }\nlet a: Width = Height { size: 1 }";
    assert_one_fault(
        text,
        only(text, "Height { size: 1 }"),
        &["`Width`", "`Height`"],
    );
}

#[test]
fn two_types_of_one_name() {
    let price = "struct Price { amount: Int }";
    let text = "let a: one::Price = two::Price { amount: 1 }";
    assert_faults(
        &[
            ("one.pleand", price),
            ("two.pleand", price),
            ("main.pleand", text),
        ],
        &[(
            "main.pleand",
            only(text, "two::Price { amount: 1 }"),
            &["`one::Price`", "`two::Price`"],
        )],
    );
}

#[test]
fn a_function_of_another_count_of_parameters() {
    let text = "fn one(n: Int) -> Int { n }\nlet a: fn(Int, Int) -> Int = one";
    assert_one_fault(
        text,
        following(text, "-> Int = ", "one"),
        &["`fn(Int, Int) -> Int`", "`fn(Int) -> Int`"],
    );
}
