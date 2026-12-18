use crate::helpers::{assert_fault, first, items_of, last};

#[test]
fn entries() {
    assert_eq!(
        items_of(
            "environment develop { on_drift: Fail, shop: cafe24::Shop { mall: \"test-mall\" } }"
        ),
        ["(environment develop (on_drift: Fail) (shop: (record cafe24::Shop (mall: (text \"test-mall\")))))"]
    );
}

#[test]
fn a_part_that_is_missing() {
    let without_a_name = "environment { on_drift: Fail }";
    assert_fault(
        without_a_name,
        first(without_a_name, "{"),
        "expected a name",
    );
    let without_a_value = "environment develop { shop }";
    assert_fault(without_a_value, last(without_a_value, "}"), "expected `:`");
}
