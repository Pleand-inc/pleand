use crate::helpers::{assert_fault, first, items_of};

#[test]
fn each_form_of_an_entry_with_two_spreads() {
    assert_eq!(
        items_of("manage shop { ..tees, tops, basic: tee(S), ..more }"),
        ["(manage shop ..tees tops (basic: (call tee S)) ..more)"]
    );
}

#[test]
fn without_an_entry() {
    assert_eq!(items_of("manage shop { }"), ["(manage shop)"]);
}

#[test]
fn without_a_target() {
    let text = "manage { tops }";
    assert_fault(text, first(text, "{"), "expected the name of a target");
}
