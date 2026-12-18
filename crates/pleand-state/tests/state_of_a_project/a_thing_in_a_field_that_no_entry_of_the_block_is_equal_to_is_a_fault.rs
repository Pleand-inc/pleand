use crate::helpers::{assert_faults, following, product, ENVIRONMENT, MAIN, TOPS};

#[test]
fn what_stands_in_the_place_of_the_entry() {
    let shirt = product("S", ", category: tops");
    for other in [
        "",
        r#", bottoms: cafe24::Category { name: "B" }"#,
        r#", all, below: cafe24::Category { name: "A", parent: all }"#,
    ] {
        let main = format!(
            "{TOPS}let all = cafe24::Category {{ name: \"all\" }}\nmanage shop {{ shirt: {shirt}{other} }}"
        );
        assert_faults(
            &main,
            ENVIRONMENT,
            &[(
                MAIN,
                following(&main, "manage shop { ", "shirt"),
                &["`shop.shirt`", "`category`", r#"`Category { name: "A" }`"#],
            )],
        );
    }
}

#[test]
fn an_entry_of_another_block() {
    let shirt = product("S", ", category: tops");
    let main = format!("{TOPS}manage shop {{ shirt: {shirt} }}\nmanage more {{ tops }}");
    assert_faults(
        &main,
        ENVIRONMENT,
        &[(MAIN, following(&main, "manage shop { ", "shirt"), &[])],
    );
}

#[test]
fn a_missing_thing_that_holds_another() {
    let shirt = product("S", ", category: below");
    let main = format!(
        r#"let all = cafe24::Category {{ name: "all" }}
let below = cafe24::Category {{ name: "A", parent: all }}
manage shop {{ shirt: {shirt} }}"#
    );
    assert_faults(
        &main,
        ENVIRONMENT,
        &[(
            MAIN,
            following(&main, "manage shop { ", "shirt"),
            &["`category`", r#"`Category { name: "A", "#],
        )],
    );
}

#[test]
fn an_entry_that_the_points_give_and_whose_field_finds_none() {
    let shirt = product("S", ", category: tops");
    let main = format!("{TOPS}let tees = [(\"tee_S\", {shirt})]\nmanage shop {{ ..tees }}");
    assert_faults(
        &main,
        ENVIRONMENT,
        &[(MAIN, following(&main, "..", "tees"), &["`shop.tee_S`"])],
    );
}
