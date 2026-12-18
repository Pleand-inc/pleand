use crate::helpers::{assert_fault, first, items_of, last};

#[test]
fn several_names_of_one_module() {
    assert_eq!(
        items_of("use cafe24::{Category, Product}"),
        ["(use cafe24 Category Product)"]
    );
}

#[test]
fn one_name() {
    assert_eq!(
        items_of("use catalog::tees::tee"),
        ["(use catalog::tees tee)"]
    );
}

#[test]
fn a_path_of_one_name() {
    let text = "use cafe24";
    assert_fault(
        text,
        first(text, "cafe24"),
        "`use` names a module and a name of it",
    );
}

#[test]
fn braces_without_a_name() {
    let text = "use cafe24::{}";
    assert_fault(text, last(text, "}"), "expected a name");
}
