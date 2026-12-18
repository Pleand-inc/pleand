use pleand_names::{BuiltIn, BuiltInVariant, Meaning};

use crate::helpers::{after, assert_faults, assert_meaning, last, names, variant};

const ENUMS_THAT_SHARE_A_VARIANT: &str =
    "enum Size { S, M }\nenum Speed { S, F }\nenum Maybe { None }\nlet b = 1\n";

#[test]
fn one_enum_in_reach_has_the_variant() {
    let text = "use catalog::tees::Colour\n\
        enum Size { S, M }\n\
        enum Shipping { Free, Fixed(Int) }\n\
        let a = [S, M]\n\
        let b = match Fixed(3000) { Free => None, Fixed(amount) => Some(amount) }\n\
        let c = Red";
    let names = names(&[
        ("catalog/tees.pleand", "enum Colour { Red }"),
        ("main.pleand", text),
    ]);
    for (at, meaning) in [
        (after(text, "[", "S"), variant("main.pleand", "Size", "S")),
        (after(text, "[", "M"), variant("main.pleand", "Size", "M")),
        (
            after(text, "match", "Fixed"),
            variant("main.pleand", "Shipping", "Fixed"),
        ),
        (
            after(text, "{ Free =>", "Free"),
            variant("main.pleand", "Shipping", "Free"),
        ),
        (
            last(text, "Fixed"),
            variant("main.pleand", "Shipping", "Fixed"),
        ),
        (
            after(text, "match", "None"),
            Meaning::BuiltIn(BuiltIn::Variant(BuiltInVariant::None)),
        ),
        (
            after(text, "match", "Some"),
            Meaning::BuiltIn(BuiltIn::Variant(BuiltInVariant::Some)),
        ),
        (
            last(text, "Red"),
            variant("catalog/tees.pleand", "Colour", "Red"),
        ),
    ] {
        assert_meaning(&names, ("main.pleand", at), &meaning);
    }
}

#[test]
fn two_enums_in_reach_have_the_variant() {
    for (line, name, enums) in [
        ("let a = S", "S", "`Size` and `Speed`"),
        ("let a = None", "None", "`Maybe` and `Option`"),
        (
            "let a = match b { S => 1, _ => 2 }",
            "S",
            "`Size` and `Speed`",
        ),
    ] {
        let text = format!("{ENUMS_THAT_SHARE_A_VARIANT}{line}");
        assert_faults(
            &[("main.pleand", &text)],
            &[(
                "main.pleand",
                Some(last(&text, name)),
                &format!(
                    "the enums {enums} have a variant `{name}`, and the variant is written with its enum"
                ),
            )],
        );
    }
}

#[test]
fn a_variant_with_its_enum() {
    let text = format!(
        "{ENUMS_THAT_SHARE_A_VARIANT}let a = [Size::S, Speed::S, Option::None, Maybe::None]\n\
        let c = match b {{ Size::S => 1, _ => 2 }}"
    );
    let names = names(&[("main.pleand", &text)]);
    for (anchor, enumeration, meaning) in [
        ("[Size::S", "Size", variant("main.pleand", "Size", "S")),
        ("Speed::S", "Speed", variant("main.pleand", "Speed", "S")),
        (
            "Option::None",
            "Option",
            Meaning::BuiltIn(BuiltIn::Variant(BuiltInVariant::None)),
        ),
        (
            "Maybe::None",
            "Maybe",
            variant("main.pleand", "Maybe", "None"),
        ),
        ("{ Size::S", "Size", variant("main.pleand", "Size", "S")),
    ] {
        assert_meaning(
            &names,
            ("main.pleand", after(&text, anchor, enumeration)),
            &meaning,
        );
    }
}

#[test]
fn no_enum_in_reach_has_the_variant() {
    let enums = "struct Price { amount: Int }\nenum Size { S }\nlet b = 1\n";
    for (line, name, says) in [
        ("let a = XL", "XL", "no enum in reach has a variant `XL`"),
        ("let a = Size::XL", "XL", "`Size` has no variant `XL`"),
        (
            "let a = Price",
            "Price",
            "no enum in reach has a variant `Price`, and `Price` is a type",
        ),
        (
            "let a = match b { XL => 1, _ => 2 }",
            "XL",
            "no enum in reach has a variant `XL`",
        ),
    ] {
        let text = format!("{enums}{line}");
        assert_faults(
            &[("main.pleand", &text)],
            &[("main.pleand", Some(last(&text, name)), says)],
        );
    }
}

#[test]
fn a_variant_with_a_name_that_is_no_enum_in_reach() {
    for (line, name, says) in [
        ("let a = Hat::S", "Hat", "no enum `Hat` is in reach"),
        ("let a = Price::S", "Price", "`Price` is no enum"),
    ] {
        let text = format!("struct Price {{ amount: Int }}\n{line}");
        assert_faults(
            &[("main.pleand", &text)],
            &[("main.pleand", Some(last(&text, name)), says)],
        );
    }
}
