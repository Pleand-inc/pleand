use crate::helpers::{assert_no_fault, assert_one_fault, following, with};

#[test]
fn each_type_that_a_text_takes() {
    let text = r#"enum Size { S, M }
let size = S
let name = "a"
let a = "{name} {1} {1.5} {size} {Fail}""#;
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_type_that_a_text_does_not_take() {
    for (name, ty) in [
        ("a", "`Bool`"),
        ("b", "`Shipping`"),
        ("c", "`List<Int>`"),
        ("d", "`Secret`"),
        ("e", "`Later<Int>`"),
        ("g", "`Option<Text>`"),
    ] {
        let text = with(
            "enum Shipping { Free, Fixed(Int) }",
            &format!(
                r#"fn f(a: Bool, b: Shipping, c: List<Int>, d: Secret, e: Later<Int>, g: Option<Text>) -> Text {{ "{{{name}}}" }}"#
            ),
        );
        assert_one_fault(
            &text,
            following(&text, "\"{", name),
            &["a text does not take", ty],
        );
    }
}
