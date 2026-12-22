use crate::helpers::{faults, folder_of_the_test, lines, run, write, PROJECT};

#[test]
fn the_types_of_a_provider() {
    let folder = folder_of_the_test("the_types_of_a_provider");
    let shop = r#"let shop = cafe24::Shop { mall: "test-mall" }"#;
    let store = r#"let store = naver::Store { account: "test-store" }"#;
    let of_cafe24 = r#"let a: cafe24::Category = Category { name: "A" }
let b: cafe24::Product = Product { code: "B", name: "B", price: 1 }"#;
    let of_naver = r#"let a: naver::Product = Product { code: "A", name: "A", price: 1 }"#;
    write(
        &folder,
        &[
            ("project.pleand", PROJECT),
            (
                "main.pleand",
                &format!("use cafe24::{{Category, Product}}\n{shop}\n{of_cafe24}\n"),
            ),
            (
                "store.pleand",
                &format!("use naver::Product\n{store}\n{of_naver}\n"),
            ),
        ],
    );
    assert_eq!(
        run(&folder, &["check"]),
        faults(&lines(&[
            "error: `cafe24::Shop` is written without `app`",
            " --> main.pleand:2:12",
            shop,
            "           ^^^^^^^^^^^^",
            "error: `naver::Store` is written without `app`",
            " --> store.pleand:2:13",
            store,
            "            ^^^^^^^^^^^^",
        ]))
    );
}

#[test]
fn a_name_that_the_provider_does_not_give_and_a_provider_that_the_tool_does_not_hold() {
    let folder = folder_of_the_test(
        "a_name_that_the_provider_does_not_give_and_a_provider_that_the_tool_does_not_hold",
    );
    for (line, word, says) in [
        (
            "let a: cafe24::Order = b",
            "Order",
            "`cafe24` gives no name `Order`",
        ),
        (
            "let a = cafe24::product",
            "product",
            "`cafe24` gives no name `product`",
        ),
        (
            "let a: naver::Category = b",
            "Category",
            "`naver` gives no name `Category`",
        ),
        (
            "let a: naver::Shop = b",
            "Shop",
            "`naver` gives no name `Shop`",
        ),
        (
            "use other::Product",
            "other",
            "the project holds no module `other`",
        ),
    ] {
        write(
            &folder,
            &[
                ("project.pleand", PROJECT),
                ("main.pleand", &format!("{line}\nlet b = 1\n")),
            ],
        );
        let start = line.find(word).unwrap();
        assert_eq!(
            run(&folder, &["check"]),
            faults(&lines(&[
                &format!("error: {says}"),
                &format!(" --> main.pleand:1:{}", start + 1),
                line,
                &format!("{}{}", " ".repeat(start), "^".repeat(word.len())),
            ]))
        );
    }
}
