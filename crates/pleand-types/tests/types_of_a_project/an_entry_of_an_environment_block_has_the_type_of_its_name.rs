use crate::helpers::{assert_faults, assert_no_fault, following};

#[test]
fn each_entry() {
    let text = r#"environment develop { records: postgres(secret("A")), on_drift: Ignore, shop: cafe24::Shop { mall: "a", app: secret("B") } }"#;
    assert_no_fault(&[("project.pleand", text)]);
}

#[test]
fn a_value_of_another_type() {
    for (text, lead, value, says) in [
        (
            r#"environment develop { records: secret("A") }"#,
            "records: ",
            r#"secret("A")"#,
            ["`Secret`", "`Records`"],
        ),
        (
            r#"environment develop { on_drift: "fail" }"#,
            "on_drift: ",
            r#""fail""#,
            ["`Text`", "`OnDrift`"],
        ),
        (
            "environment develop { shop: 1 }",
            "shop: ",
            "1",
            ["`Int`", "takes a target of a provider"],
        ),
        (
            r#"environment develop { shop: cafe24::Category { name: "A" } }"#,
            "shop: ",
            r#"cafe24::Category { name: "A" }"#,
            ["`Category`", "takes a target of a provider"],
        ),
    ] {
        assert_faults(
            &[("project.pleand", text)],
            &[("project.pleand", following(text, lead, value), &says)],
        );
    }
}
