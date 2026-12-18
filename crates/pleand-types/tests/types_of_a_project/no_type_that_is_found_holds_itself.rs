use crate::helpers::{assert_one_fault, following};

#[test]
fn a_function_that_is_given_itself() {
    let text = "let a = |x| x(x)";
    assert_one_fault(text, following(text, "x(", "x"), &["would hold itself"]);
}
