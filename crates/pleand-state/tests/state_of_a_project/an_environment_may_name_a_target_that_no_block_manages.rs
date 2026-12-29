use crate::helpers::{found, TOPS};

#[test]
fn a_target_whose_block_was_taken_out() {
    let project = r#"environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "m" }, old: naver::Store { store: "o" } }"#;
    assert_eq!(
        found(&format!("{TOPS}manage shop {{ tops }}"), project)
            .unwrap()
            .things
            .len(),
        1
    );
}
