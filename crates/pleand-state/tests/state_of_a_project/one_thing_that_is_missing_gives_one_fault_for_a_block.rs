use crate::helpers::{assert_faults, following, product, ENVIRONMENT, MAIN, TOPS};

#[test]
fn entries_that_refer_to_one_missing_thing_and_one_that_refers_to_another() {
    let entries: Vec<String> = (0..100)
        .map(|n| format!("tee_{n}: {}", product(&format!("T{n}"), ", category: tops")))
        .collect();
    let last = product("L", ", category: cafe24::Category { name: \"B\" }");
    let main = format!(
        "{TOPS}manage shop {{\n{},\nlast: {last},\n}}",
        entries.join(",\n")
    );
    assert_faults(
        &main,
        ENVIRONMENT,
        &[
            (
                MAIN,
                following(&main, "manage shop {\n", "tee_0"),
                &["`shop.tee_0`", r#"name: "A""#],
            ),
            (
                MAIN,
                following(&main, ",\n", "last"),
                &["`shop.last`", r#"name: "B""#],
            ),
        ],
    );
}

#[test]
fn two_blocks_that_lack_the_same_thing() {
    let shirt = product("S", ", category: tops");
    let main = format!("{TOPS}manage shop {{ shirt: {shirt} }}\nmanage more {{ shirt: {shirt} }}");
    assert_faults(
        &main,
        ENVIRONMENT,
        &[
            (
                MAIN,
                following(&main, "manage shop { ", "shirt"),
                &["`shop.shirt`"],
            ),
            (
                MAIN,
                following(&main, "manage more { ", "shirt"),
                &["`more.shirt`"],
            ),
        ],
    );
}
