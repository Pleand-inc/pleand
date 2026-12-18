use crate::helpers::{assert_no_fault, assert_one_fault, following, MAIN};

const TEE: &str = "let tee = cafe24::Category { name: \"A\" }\n";

#[test]
fn a_name_that_is_there_already() {
    for (entries, lead, place) in [
        ("tee, ..more", "tee, ..", "more"),
        ("..more, tee", "..more, ", "tee"),
        ("..more, ..more", "..more, ..", "more"),
        (
            r#"..[("tee", tee), ("tee", tee)]"#,
            "..",
            r#"[("tee", tee), ("tee", tee)]"#,
        ),
    ] {
        let text = format!(
            "{TEE}let more = [(\"tee\", cafe24::Category {{ name: \"B\" }})]\nmanage shop {{ {entries} }}"
        );
        assert_one_fault(
            &text,
            following(&text, lead, place),
            &["`shop` has two things of the name `tee`"],
        );
    }
}

#[test]
fn one_name_in_two_blocks() {
    let text = format!("{TEE}manage shop {{ ..[(\"tee\", tee)] }}\nmanage other {{ tee }}");
    assert_no_fault(&[(MAIN, &text)]);
}
