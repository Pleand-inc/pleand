use crate::helpers::{assert_faults, assert_one_fault, only, MAIN};

const PRICES: &str = "catalog/prices.pleand";

#[test]
fn two_items_with_a_fault_each() {
    let text = "let a = div(1, 0)\nlet b = div(2, 0)";
    assert_faults(
        &[(MAIN, text)],
        &[
            (MAIN, only(text, "div(1, 0)"), &[]),
            (MAIN, only(text, "div(2, 0)"), &[]),
        ],
    );
}

#[test]
fn an_item_that_uses_one_with_a_fault() {
    let text = r#"let b = a + 1
let a = div(1, 0)
manage shop { ..[("tee_{b}", cafe24::Category { name: "A" })] }"#;
    assert_one_fault(text, only(text, "div(1, 0)"), &[]);
}

#[test]
fn one_place_that_two_items_reach() {
    let text = "fn f(n: Int) -> Int { div(n, 0) }\nlet a = f(1)\nlet b = f(2)";
    assert_one_fault(text, only(text, "div(n, 0)"), &["`div(1, 0)`"]);
}

#[test]
fn one_place_that_items_of_two_files_reach() {
    let prices = "fn f(n: Int) -> Int { div(n, 0) }\nlet a = f(1)";
    assert_faults(
        &[(MAIN, "let b = catalog::prices::f(2)"), (PRICES, prices)],
        &[(PRICES, only(prices, "div(n, 0)"), &["`div(1, 0)`"])],
    );
}

#[test]
fn two_faults_in_one_item() {
    for text in [
        "let a = [div(1, 0), div(2, 0)]",
        "let a = div(div(1, 0), 0)",
        r#"manage shop { tee: cafe24::Category { name: "{div(1, 0)} {div(2, 0)}" } }"#,
    ] {
        assert_one_fault(text, only(text, "div(1, 0)"), &[]);
    }
}

#[test]
fn an_item_without_a_fault_after_one_that_holds_two() {
    for text in [
        "let a = [div(1, 0), div(2, 0)]\nlet b = 1",
        "let a = [1, 2].map(|n| div(n, 0) + div(3, 0))\nlet b = [1].map(|n| n)",
    ] {
        let first = if text.contains("div(1, 0)") {
            "div(1, 0)"
        } else {
            "div(n, 0)"
        };
        assert_one_fault(text, only(text, first), &[]);
    }
}
