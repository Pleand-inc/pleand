use pleand_syntax::{read, Fault};

use crate::helpers::{assert_fault, first, items_of};

#[test]
fn a_comment_and_blank_lines_between_items() {
    assert_eq!(
        items_of("let a = 1\n\n// the price\nlet b = 2\nlet c = \"x\"\n"),
        ["(let a = 1)", "(let b = 2)", "(let c = (text \"x\"))"]
    );
}

#[test]
fn tabs_and_lines_that_end_with_a_carriage_return() {
    assert_eq!(
        items_of("let\ta = 1\r\nlet b = 2"),
        ["(let a = 1)", "(let b = 2)"]
    );
}

#[test]
fn bytes_that_are_not_utf8() {
    let fault = read(b"let a = \"\xff\"").unwrap_err();
    assert!(matches!(fault, Fault::NotUtf8(_)));
    assert_eq!(fault.span(), None);
    assert!(fault.to_string().contains("the file is not UTF-8"));
}

#[test]
fn a_character_that_starts_no_word() {
    let text = "let a = 1 @ 2";
    assert_fault(text, first(text, "@"), "`@` starts no word");
}

#[test]
fn a_slash_that_starts_no_comment() {
    let text = "let a = 1 / 2";
    assert_fault(text, first(text, "/"), "`/` starts no word");
}
