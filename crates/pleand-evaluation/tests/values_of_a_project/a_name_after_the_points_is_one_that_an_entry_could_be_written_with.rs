use crate::helpers::{assert_no_fault, assert_one_fault, faults_in, following, MAIN};

fn list_with(name: &str) -> String {
    format!(r#"[("{name}", cafe24::Category {{ name: "A" }})]"#)
}

fn block_with(name: &str) -> String {
    format!("manage shop {{ ..{} }}", list_with(name))
}

#[test]
fn texts_that_are_no_name_of_an_entry() {
    for name in [
        "",
        "Tee",
        "tee S",
        "1tee",
        "tee-s",
        "상의",
        "let",
        r#"tee\{\}\"\\"#,
    ] {
        let text = block_with(name);
        assert_one_fault(
            &text,
            following(&text, "..", &list_with(name)),
            &["an entry cannot have the name", &format!("\"{name}\"")],
        );
    }
}

#[test]
fn a_name_with_an_end_of_line() {
    let text = block_with(r"tee\nS");
    let found = faults_in(&[(MAIN, &text)]);
    let messages: Vec<String> = found.iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains(r#""tee\nS""#), "{messages:?}");
    assert!(!messages[0].contains('\n'), "{messages:?}");
}

#[test]
fn texts_that_are() {
    for name in ["tee", "_tee", "tee_S", "t1"] {
        assert_no_fault(&[(MAIN, &block_with(name))]);
    }
}
