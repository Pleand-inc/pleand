use crate::helpers::{assert_faults, following, found, PROJECT, TOPS};

const TWO_ENVIRONMENTS: &str = r#"environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "m" } }
environment main { records: postgres(secret("A")), shop: naver::Store { store: "m" } }"#;

#[test]
fn a_target_of_another_provider_in_one_environment() {
    assert_faults(
        &format!("{TOPS}manage shop {{ tops }}"),
        TWO_ENVIRONMENTS,
        &[(
            PROJECT,
            following(TWO_ENVIRONMENTS, "shop: ", r#"naver::Store { store: "m" }"#),
            &["`shop` is a target of `naver`", "are of `cafe24`"],
        )],
    );
}

#[test]
fn a_block_without_an_entry() {
    let project = found("manage shop { }", TWO_ENVIRONMENTS).unwrap();
    assert_eq!(project.things, []);
}

#[test]
fn a_product_of_naver_in_the_block_of_a_shop_of_cafe24() {
    let main = r#"manage shop { shirt: naver::Product { code: "SHIRT", name: "기본 셔츠", price: 12000 } }"#;
    let shop = r#"cafe24::Shop { mall: "test-mall", app: secret("CAFE24_APP") }"#;
    let project =
        format!(r#"environment develop {{ records: postgres(secret("A")), shop: {shop} }}"#);
    assert_faults(
        main,
        &project,
        &[(
            PROJECT,
            following(&project, "shop: ", shop),
            &["`shop` is a target of `cafe24`", "are of `naver`"],
        )],
    );
}
