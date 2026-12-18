use crate::helpers::{assert_faults, following, MAIN, TOPS};

const TWO_ENVIRONMENTS: &str = r#"environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "m" } }
environment main { records: postgres(secret("A")), shop: naver::Store { store: "m" } }"#;

#[test]
fn things_of_two_providers_in_one_block() {
    let main = format!(
        r#"{TOPS}manage shop {{ tops, second: naver::Item {{ name: "B" }}, third: naver::Item {{ name: "C" }} }}"#
    );
    assert_faults(
        &main,
        TWO_ENVIRONMENTS,
        &[(
            MAIN,
            following(&main, "tops, ", "second"),
            &["`shop.second`", "`naver`", "`cafe24`"],
        )],
    );
}

#[test]
fn a_list_after_the_points_that_gives_a_thing_of_a_second_provider() {
    let main = format!(
        r#"{TOPS}let others = [("item", naver::Item {{ name: "B" }})]
manage shop {{ tops, ..others }}"#
    );
    assert_faults(
        &main,
        TWO_ENVIRONMENTS,
        &[(MAIN, following(&main, "..", "others"), &["`shop.item`"])],
    );
}
