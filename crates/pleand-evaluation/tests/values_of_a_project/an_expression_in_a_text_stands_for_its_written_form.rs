use crate::helpers::assert_values;

#[test]
fn each_type_that_a_text_takes() {
    assert_values(
        r#"enum Size { S, M }
let name = "기본"
let size = M
let a = "{name}: {12} {-5} {9.90} {10.0} {-0.5} {size} {Fail}""#,
        &[("a", r#""기본: 12 -5 9.9 10 -0.5 M Fail""#)],
    );
}
