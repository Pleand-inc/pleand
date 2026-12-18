use crate::helpers::{assert_fault, assert_fault_at, first, span};

#[test]
fn two_faults_in_one_file() {
    let text = "let a = @\nlet b = @";
    assert_fault_at(text, first(text, "@"));
}

#[test]
fn a_fault_at_the_end_of_the_file() {
    for text in ["let a =", "let a =\n"] {
        assert_fault(text, span(7, 7), "expected an expression");
    }
}

#[test]
fn the_offsets_of_a_part_after_characters_of_several_bytes() {
    assert_fault_at("let a = [\"상의\", 9223372036854775808]", span(19, 38));
}
