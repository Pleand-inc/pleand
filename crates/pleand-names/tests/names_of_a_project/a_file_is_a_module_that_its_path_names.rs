use crate::helpers::{assert_faults, assert_meaning, item, last, names};

#[test]
fn a_file_at_the_top_and_a_file_in_a_folder() {
    let hats = "let a = main::top\nlet b = catalog::tees::tee";
    let names = names(&[
        ("main.pleand", "let top = 1"),
        ("catalog/tees.pleand", "let tee = 1"),
        ("catalog/hats.pleand", hats),
    ]);
    assert_meaning(
        &names,
        ("catalog/hats.pleand", last(hats, "main")),
        &item("main.pleand", "top"),
    );
    assert_meaning(
        &names,
        ("catalog/hats.pleand", last(hats, "catalog")),
        &item("catalog/tees.pleand", "tee"),
    );
}

#[test]
fn a_part_of_a_path_that_is_no_name_of_a_module() {
    for (path, part) in [
        ("Catalog/tees.pleand", "Catalog"),
        ("catalog/my-tees.pleand", "my-tees"),
        ("catalog/tees.v2.pleand", "tees.v2"),
        ("catalog/match.pleand", "match"),
    ] {
        assert_faults(
            &[(path, "let a = 1")],
            &[(
                path,
                None,
                &format!(
                    "a part of the path of a module is a name that starts with a lower-case letter, and is no keyword: `{part}` is none"
                ),
            )],
        );
    }
}
