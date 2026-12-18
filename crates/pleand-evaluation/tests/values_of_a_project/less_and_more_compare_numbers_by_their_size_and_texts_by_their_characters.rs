use crate::helpers::assert_values;

#[test]
fn numbers() {
    assert_values(
        "let a = [1 < 2, 2 < 2, 2 <= 2, 3 <= 2, 3 > 2, 2 > 2, 2 >= 2, 2 >= 3, -2 < -1]
let b = [1.5 < 1.25, 1.25 < 1.5, 10.0 > 9.9, -1.5 < 1.0, 1.50 <= 1.5, 1.5 >= 1.50, 1.25 >= 1.5]",
        &[
            (
                "a",
                "[true, false, true, false, true, false, true, false, true]",
            ),
            ("b", "[false, true, true, true, true, true, false]"),
        ],
    );
}

#[test]
fn texts() {
    assert_values(
        r#"let a = ["B" < "a", "a" < "ab", "ab" < "b", "가" < "나", "z" < "가", "a" < "a"]
let b = ["a" <= "a", "b" <= "a", "b" > "a", "a" > "a", "a" >= "a", "a" >= "b"]"#,
        &[
            ("a", "[true, true, true, true, true, false]"),
            ("b", "[true, false, true, false, true, false]"),
        ],
    );
}

#[test]
fn a_number_of_fewer_places_that_is_less() {
    assert_values(
        "let a = [0.5 < 0.75, 0.75 < 0.5, 0.75 > 0.5, -0.5 > -0.75]",
        &[("a", "[true, false, true, true]")],
    );
}
