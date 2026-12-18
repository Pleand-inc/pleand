use crate::helpers::value_of;

#[test]
fn a_name_before_the_block_of_an_if_and_before_the_cases_of_a_match() {
    assert_eq!(
        value_of("let a = if size == L { 10000 } else { 9000 }", "a"),
        "(if (== size L) {10000} {9000})"
    );
    assert_eq!(
        value_of("let b = match size { S => 1, _ => 2 }", "b"),
        "(match size (S => 1) (_ => 2))"
    );
}

#[test]
fn a_record_between_parentheses_brackets_or_braces_in_a_condition() {
    assert_eq!(
        value_of(
            "let a = if price == (Price { amount: 1 }) { 1 } else { 2 }",
            "a"
        ),
        "(if (== price (record Price (amount: 1))) {1} {2})"
    );
    assert_eq!(
        value_of(
            "let b = if prices == [Price { amount: 1 }] { 1 } else { 2 }",
            "b"
        ),
        "(if (== prices [(record Price (amount: 1))]) {1} {2})"
    );
    assert_eq!(
        value_of(
            "let c = if { Price { amount: 1 } } == price { 1 } else { 2 }",
            "c"
        ),
        "(if (== {(record Price (amount: 1))} price) {1} {2})"
    );
}
