use pleand_syntax::{is_the_name_of_a_value, read, Keyword};

use crate::helpers::{assert_fault, assert_fault_at, first, last, span};

#[test]
fn an_upper_case_name_where_a_lower_case_one_is_expected() {
    for (text, name) in [
        ("let Tops = 1", "Tops"),
        ("fn Fee() -> Int { 0 }", "Fee"),
        ("fn fee(Amount: Int) -> Int { 0 }", "Amount"),
        ("struct Price { Amount: Int }", "Amount"),
        ("let a = Price { Amount: 1 }", "Amount"),
        ("manage shop { Tops: tops }", "Tops"),
        ("use Catalog::tee", "Catalog"),
        ("manage Shop { }", "Shop"),
        ("environment Develop { }", "Develop"),
    ] {
        assert_fault(
            text,
            first(text, name),
            "such a name starts with a lower-case letter",
        );
    }
}

#[test]
fn a_lower_case_name_where_a_type_or_a_variant_is_declared() {
    for (text, name) in [
        ("enum size { S }", "size"),
        ("struct price { amount: Int }", "price"),
        ("enum Size { s }", "s"),
    ] {
        assert_fault(
            text,
            last(text, name),
            "such a name starts with an upper-case letter",
        );
    }
}

#[test]
fn a_keyword_where_a_name_is_expected() {
    for keyword in [
        "use",
        "let",
        "fn",
        "struct",
        "enum",
        "match",
        "if",
        "else",
        "manage",
        "environment",
        "true",
        "false",
    ] {
        let text = format!("let {keyword} = 1");
        assert_fault(
            &text,
            span(4, 4 + keyword.len()),
            &format!("`{keyword}` is a keyword"),
        );
    }
}

#[test]
fn the_keyword_of_a_word() {
    assert_eq!(Keyword::of("match"), Some(Keyword::Match));
    assert_eq!(Keyword::of("tees"), None);
}

#[test]
fn a_letter_outside_ascii_in_a_name() {
    for text in ["let 상의 = 1", "let top상의 = 1"] {
        assert_fault_at(text, first(text, "상"));
    }
}

#[test]
fn a_text_that_is_the_name_of_a_value_is_one_that_a_let_takes() {
    for (text, is_one) in [
        ("tee", true),
        ("_", true),
        ("_1", true),
        ("tee_S2", true),
        ("lets", true),
        ("", false),
        ("Tee", false),
        ("1tee", false),
        ("tee-1", false),
        ("tee s", false),
        ("tée", false),
        ("티", false),
        ("let", false),
        ("true", false),
    ] {
        assert_eq!(is_the_name_of_a_value(text), is_one, "{text:?}");
        let written = format!("let {text} = 1");
        assert_eq!(read(written.as_bytes()).is_ok(), is_one, "{written:?}");
    }
}
