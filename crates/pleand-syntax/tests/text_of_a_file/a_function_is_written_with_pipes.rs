use crate::helpers::{assert_fault_at, first, value_of};

#[test]
fn one_parameter_and_two() {
    assert_eq!(
        value_of("let a = sizes.map(|size| tee(size))", "a"),
        "(method map sizes (fn |size| (call tee size)))"
    );
    assert_eq!(
        value_of("let b = prices.fold(0, |sum, price| sum + price)", "b"),
        "(method fold prices 0 (fn |sum price| (+ sum price)))"
    );
}

#[test]
fn pipes_without_a_parameter_and_pipes_without_an_expression() {
    let without_a_parameter = "let a = sizes.map(|| 1)";
    assert_fault_at(without_a_parameter, first(without_a_parameter, "||"));
    let without_an_expression = "let a = sizes.map(|size|)";
    assert_fault_at(without_an_expression, first(without_an_expression, ")"));
}
