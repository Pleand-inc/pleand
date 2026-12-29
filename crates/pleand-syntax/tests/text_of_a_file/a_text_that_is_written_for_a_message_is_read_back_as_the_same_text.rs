use pleand_syntax::{written_text, ExprKind, TextPart};

use crate::helpers::value_tree;

#[test]
fn each_character_that_stands_for_itself_after_a_backslash_and_an_end_of_line() {
    let text = "a \"b\" {c} \\n \n 가";
    let written = written_text(text);
    assert_eq!(written, r#""a \"b\" \{c\} \\n \n 가""#);
    assert_eq!(
        value_tree(&format!("let a = {written}"), "a").kind,
        ExprKind::Text(vec![TextPart::Chars(text.to_owned())])
    );
}
