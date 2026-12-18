use crate::helpers::{assert_faults, faults_in, only, MAIN};

#[test]
fn a_let_and_an_entry_that_call_a_function_of_another_file() {
    let prices = "fn half(n: Int) -> Int { div(n, 0) }";
    for (main, item) in [
        ("let a = catalog::prices::half(4)", "`a` in main.pleand"),
        (
            r#"manage shop { tee: cafe24::Product { code: "T", name: "T", price: catalog::prices::half(4) } }"#,
            "`tee` of `shop` in main.pleand",
        ),
    ] {
        assert_faults(
            &[(MAIN, main), ("catalog/prices.pleand", prices)],
            &[(
                "catalog/prices.pleand",
                only(prices, "div(n, 0)"),
                &["`div(4, 0)`", item],
            )],
        );
    }
}

#[test]
fn a_list_after_that_calls_a_function_of_another_file() {
    let tees = r#"fn all(n: Int) -> List<(Text, cafe24::Category)> { [("tee", cafe24::Category { name: "{div(1, n)}" })] }"#;
    assert_faults(
        &[
            (MAIN, "manage shop {\n..catalog::tees::all(0)\n}"),
            ("catalog/tees.pleand", tees),
        ],
        &[(
            "catalog/tees.pleand",
            only(tees, "div(1, n)"),
            &["`..` on line 2 of `shop` in main.pleand"],
        )],
    );
}

#[test]
fn a_fault_inside_the_item() {
    for text in [
        "let a = div(4, 0)",
        r#"manage shop { tee: cafe24::Category { name: "{div(4, 0)}" } }"#,
    ] {
        let messages: Vec<String> = faults_in(&[(MAIN, text)])
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(messages, ["`div(4, 0)` divides by zero"]);
    }
}

#[test]
fn an_item_that_another_item_reads_first() {
    let prices = "fn half(n: Int) -> Int { div(n, 0) }";
    assert_faults(
        &[
            (MAIN, "let a = b + 1\nlet b = catalog::prices::half(4)"),
            ("catalog/prices.pleand", prices),
        ],
        &[(
            "catalog/prices.pleand",
            only(prices, "div(n, 0)"),
            &["`div(4, 0)`", "`b` in main.pleand"],
        )],
    );
}
