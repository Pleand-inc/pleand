use crate::helpers::{assert_faults, following, product, things_in, ENVIRONMENT, MAIN, TOPS};

#[test]
fn two_entries_that_are_equal() {
    for (block, lead, part) in [
        ("{ tops, more: tops }", "more: ", "tops"),
        ("{ tops, ..[(\"more\", tops)] }", "..", "[(\"more\", tops)]"),
    ] {
        let main = format!("{TOPS}manage shop {block}");
        assert_faults(
            &main,
            ENVIRONMENT,
            &[(
                MAIN,
                following(&main, lead, part),
                &["`shop.more`", "`shop.tops`"],
            )],
        );
    }
}

#[test]
fn three_entries_that_are_equal_and_a_field_that_holds_their_thing() {
    let shirt = product("S", ", category: tops");
    let main = format!("{TOPS}manage shop {{ tops, more: tops, last: tops, shirt: {shirt} }}");
    assert_faults(
        &main,
        ENVIRONMENT,
        &[
            (
                MAIN,
                following(&main, "more: ", "tops"),
                &["`shop.more`", "`shop.tops`"],
            ),
            (
                MAIN,
                following(&main, "last: ", "tops"),
                &["`shop.last`", "`shop.tops`"],
            ),
        ],
    );
}

#[test]
fn a_list_after_the_points_that_gives_equal_entries() {
    let list = r#"range(0, 100).map(|n| ("tee_{n}", tops))"#;
    let main = format!("{TOPS}manage shop {{ ..{list} }}");
    assert_faults(
        &main,
        ENVIRONMENT,
        &[(
            MAIN,
            following(&main, "..", list),
            &["`shop.tee_1`", "`shop.tee_0`"],
        )],
    );
}

#[test]
fn entries_that_differ() {
    for (one, two) in [
        ("", ", stock: 0"),
        ("", ", selling: false"),
        ("", ", display: false"),
        (", selling: true", ", selling: false"),
        (", display: true", ", display: false"),
    ] {
        let main = format!(
            "manage shop {{ one: {}, two: {} }}",
            product("S", one),
            product("S", two)
        );
        let shown = |name: &str, rest: &str| {
            format!("shop.{name} cafe24::Product {{ code: \"S\", price: 1{rest} }}")
        };
        assert_eq!(things_in(&main), [shown("one", one), shown("two", two)]);
    }
}

#[test]
fn equal_entries_of_two_blocks() {
    let main = format!("{TOPS}manage shop {{ tops }}\nmanage more {{ tops }}");
    assert_eq!(things_in(&main).len(), 2);
}
