use crate::helpers::{assert_faults, assert_meaning, item, last, names, part};

#[test]
fn a_name_of_a_file_in_a_folder_that_bears_the_name_of_a_provider() {
    let main = "use cafe24::items::item";
    assert_faults(
        &[
            ("cafe24/items.pleand", "let item = 1"),
            ("main.pleand", main),
        ],
        &[
            (
                "cafe24/items.pleand",
                None,
                "`cafe24` is the module of a provider",
            ),
            (
                "main.pleand",
                Some(part(main, "cafe24::items")),
                "the project holds no module `cafe24::items`",
            ),
        ],
    );
}

#[test]
fn a_file_at_the_top_that_bears_the_name_of_a_provider() {
    for path in ["cafe24.pleand", "cafe24/items.pleand"] {
        assert_faults(
            &[(path, "let a = 1")],
            &[(path, None, "`cafe24` is the module of a provider")],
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
