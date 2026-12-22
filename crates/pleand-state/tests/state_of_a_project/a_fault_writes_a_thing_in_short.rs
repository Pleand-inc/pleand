use crate::helpers::{assert_faults, following, ENVIRONMENT, MAIN};

fn assert_written(field: &str, thing: &str, written: &str) {
    let main = format!(
        "let all = cafe24::Category {{ name: \"all\" }}\nmanage shop {{ shirt: cafe24::Product {{ code: \"S\", price: 1, {field}: {thing} }} }}"
    );
    assert_faults(
        &main,
        ENVIRONMENT,
        &[(
            MAIN,
            following(&main, "manage shop { ", "shirt"),
            &[&format!(" holds `{written}`, and no entry")],
        )],
    );
}

#[test]
fn a_thing_that_holds_a_thing_and_a_long_text() {
    let text = "가".repeat(40);
    assert_written(
        "category",
        &format!("cafe24::Category {{ name: \"{text}나\", parent: all }}"),
        &format!("Category {{ name: \"{text}…\", parent: Category {{ … }} }}"),
    );
}

#[test]
fn a_value_of_each_other_kind() {
    let text = "가".repeat(40);
    let fields = format!(
        r#"width: -4, is_wide: true, key: secret("NAME"), title: "a \"b\"", note: "{text}""#
    );
    assert_written(
        "banner",
        &format!("cafe24::Banner {{ {fields} }}"),
        &format!("Banner {{ {fields} }}"),
    );
}
