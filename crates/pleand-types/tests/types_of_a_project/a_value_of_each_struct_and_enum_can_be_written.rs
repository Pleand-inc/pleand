use crate::helpers::{assert_faults, assert_no_fault, assert_one_fault, following};

#[test]
fn a_type_that_holds_itself_where_it_can_end() {
    for text in [
        "struct Branch { name: Text, below: List<Branch> }",
        "struct Link { next: Option<Link> }",
        "enum Tree { Leaf, Node(Tree, Tree) }",
        "struct Step { next: fn() -> Step }",
    ] {
        assert_no_fault(&[("main.pleand", text)]);
    }
}

#[test]
fn a_type_that_holds_itself_without_an_end() {
    for (text, keyword, name, says) in [
        (
            "struct Loop { next: Loop }",
            "struct ",
            "Loop",
            "no value of `Loop` can be written",
        ),
        (
            "struct Pair { both: (Int, Pair) }",
            "struct ",
            "Pair",
            "no value of `Pair` can be written",
        ),
        (
            "enum Chain { Next(Chain) }",
            "enum ",
            "Chain",
            "no value of `Chain` can be written",
        ),
    ] {
        assert_one_fault(
            text,
            following(text, keyword, name),
            &[says, "each needs another"],
        );
    }
}

#[test]
fn two_types_that_hold_each_other() {
    let text = "struct One { two: Two }\nstruct Two { one: One }";
    assert_faults(
        &[("main.pleand", text)],
        &[
            ("main.pleand", following(text, "struct ", "One"), &["`One`"]),
            ("main.pleand", following(text, "struct ", "Two"), &["`Two`"]),
        ],
    );
}

#[test]
fn a_type_that_holds_one_without_a_value() {
    let text = "struct Loop { next: Loop }\nstruct Outer { loop: Loop }";
    assert_one_fault(text, following(text, "struct ", "Loop"), &["`Loop`"]);
}

#[test]
fn a_type_that_ends_in_another_type() {
    let text = "\
struct Price { amount: Int }
struct Offer { first: Price, second: Price }
enum Chain { End(Offer, Price), Next(Chain) }";
    assert_no_fault(&[("main.pleand", text)]);
}

#[test]
fn a_type_that_needs_itself_beside_another_type() {
    let text = "struct Price { amount: Int }\nstruct Loop { price: Price, next: Loop }";
    assert_one_fault(text, following(text, "struct ", "Loop"), &["`Loop`"]);
}
