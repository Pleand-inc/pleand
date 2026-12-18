use crate::helpers::{assert_faults, following, MAIN};

#[test]
fn a_block_of_each_name() {
    let main = "manage records { }\nmanage on_drift { }";
    assert_faults(
        main,
        r#"environment develop { records: postgres(secret("A")) }"#,
        &[
            (
                MAIN,
                following(main, "manage ", "records"),
                &["no target has the name `records`"],
            ),
            (
                MAIN,
                following(main, "manage ", "on_drift"),
                &["no target has the name `on_drift`"],
            ),
        ],
    );
}
