use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn each_operator_with_a_type_that_it_takes() {
    let text = r#"let a = [1 + 2 * 3 - -4]
let b = [1.5 + 2.5 * 3.5 - -4.5]
let c = [!true && false || 1 < 2, 1.5 <= 2.5, "a" > "b", 2 >= 1, 1 == 1, 1 != 1]"#;
    assert_no_fault(&[("main.pleand", text)]);
    for (value, ty) in [
        ("a", "`List<Int>`"),
        ("b", "`List<Decimal>`"),
        ("c", "`List<Bool>`"),
    ] {
        let probed = with(text, &format!("let probe: Records = {value}"));
        assert_one_fault(
            &probed,
            following(&probed, "let probe: Records = ", value),
            &["`Records`", ty],
        );
    }
}

#[test]
fn two_sides_of_different_types() {
    for (text, operator, right, names) in [
        ("let a = 1 + 1.5", "+ ", "1.5", ["`Int`", "`Decimal`"]),
        ("let a = 1.5 * 1", "* ", "1", ["`Decimal`", "`Int`"]),
        (r#"let a = "a" + 1"#, "+ ", "1", ["`Text`", "`Int`"]),
        (r#"let a = 1 < "2""#, "< ", r#""2""#, ["`Int`", "`Text`"]),
        ("let a = 1 == 1.5", "== ", "1.5", ["`Int`", "`Decimal`"]),
        (r#"let a = 1 != "1""#, "!= ", r#""1""#, ["`Int`", "`Text`"]),
    ] {
        assert_one_fault(text, following(text, operator, right), &names);
    }
}

#[test]
fn a_type_that_the_operator_does_not_take() {
    for (text, lead, value, names) in [
        (r#"let a = "a" + "b""#, "= ", r#""a""#, ["`+`", "`Text`"]),
        ("let a = true - false", "= ", "true", ["`-`", "`Bool`"]),
        (r#"let a = "a" * "b""#, "= ", r#""a""#, ["`*`", "`Text`"]),
        (r#"let a = -"a""#, "-", r#""a""#, ["`-`", "`Text`"]),
        ("let a = !1", "!", "1", ["`!`", "`Int`"]),
        ("let a = 1 && true", "= ", "1", ["`&&`", "`Int`"]),
        ("let a = true || 1", "|| ", "1", ["`||`", "`Int`"]),
        ("let a = true < false", "= ", "true", ["`<`", "`Bool`"]),
        ("let a = true <= false", "a = ", "true", ["`<=`", "`Bool`"]),
        ("let a = true > false", "= ", "true", ["`>`", "`Bool`"]),
        ("let a = true >= false", "a = ", "true", ["`>=`", "`Bool`"]),
    ] {
        assert_one_fault(text, following(text, lead, value), &names);
    }
}

#[test]
fn an_operator_between_parameters() {
    let text =
        "let a: fn(Int, Int) -> Int = |x, y| x + y\nlet b: fn(Text, Text) -> Text = |x, y| x + y";
    assert_one_fault(
        text,
        following(text, "-> Text = |x, y| ", "x"),
        &["`+`", "`Text`"],
    );
}
