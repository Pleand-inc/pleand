#![cfg(test)]

use pleand_syntax::Span;

use crate::helpers::{assert_faults, assert_meaning, item, last, names};

fn module_of_a_provider(provider: &str) -> String {
    format!("`{provider}` is the module of a provider")
}

fn assert_a_name_of_the_file_is_not_found(
    (provider, file): (&str, &str),
    main: &str,
    (part_with_the_fault, says): (&str, &str),
) {
    let of_the_provider = module_of_a_provider(provider);
    let start = main.rfind(part_with_the_fault).unwrap();
    let span = Span {
        start,
        end: start + part_with_the_fault.len(),
    };
    let mut expected = [
        (file, None, of_the_provider.as_str()),
        ("main.pleand", Some(span), says),
    ];
    expected.sort_by_key(|(file, _, _)| *file);
    assert_faults(&[(file, "let item = 1"), ("main.pleand", main)], &expected);
}

#[test]
fn a_name_of_a_file_in_a_folder_that_bears_the_name_of_a_provider() {
    for provider in ["cafe24", "naver"] {
        let module = format!("{provider}::items");
        for main in [
            format!("use {module}::item"),
            format!("let a = {module}::item"),
        ] {
            assert_a_name_of_the_file_is_not_found(
                (provider, &format!("{provider}/items.pleand")),
                &main,
                (&module, &format!("the project holds no module `{module}`")),
            );
        }
    }
}

#[test]
fn a_name_of_a_file_at_the_top_that_bears_the_name_of_a_provider() {
    for provider in ["cafe24", "naver"] {
        for main in [
            format!("use {provider}::item"),
            format!("let a = {provider}::item"),
        ] {
            assert_a_name_of_the_file_is_not_found(
                (provider, &format!("{provider}.pleand")),
                &main,
                ("item", &format!("`{provider}` gives no name `item`")),
            );
        }
    }
}

#[test]
fn a_file_at_the_top_that_bears_the_name_of_a_provider() {
    for (path, provider) in [
        ("cafe24.pleand", "cafe24"),
        ("cafe24/items.pleand", "cafe24"),
        ("naver.pleand", "naver"),
        ("naver/items.pleand", "naver"),
    ] {
        assert_faults(
            &[(path, "let a = 1")],
            &[(path, None, &module_of_a_provider(provider))],
        );
    }
}

#[test]
fn a_file_below_the_top_that_bears_the_name_of_a_provider() {
    let main = "use catalog::cafe24::a";
    let names = names(&[
        ("catalog/cafe24.pleand", "let a = 1"),
        ("main.pleand", main),
    ]);
    assert_meaning(
        &names,
        ("main.pleand", last(main, "a")),
        &item("catalog/cafe24.pleand", "a"),
    );
}
