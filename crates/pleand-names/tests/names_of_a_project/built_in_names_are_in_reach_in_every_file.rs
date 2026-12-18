use std::fs;

use pleand_names::{BuiltIn, BuiltInFunction, BuiltInType, BuiltInVariant, Meaning};

use crate::helpers::{assert_faults, assert_meaning, first, names};

fn of_the_example(file: &str) -> String {
    let path = format!("{}/../../examples/shop/{file}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(path).unwrap()
}

#[test]
fn built_in_names_in_the_files_of_the_example_project() {
    let main = of_the_example("main.pleand");
    let project = of_the_example("project.pleand");
    let names = names(&[("main.pleand", &main), ("project.pleand", &project)]);
    for (word, built_in) in [
        ("postgres", BuiltIn::Function(BuiltInFunction::Postgres)),
        ("secret", BuiltIn::Function(BuiltInFunction::Secret)),
        ("Fail", BuiltIn::Variant(BuiltInVariant::Fail)),
    ] {
        assert_meaning(
            &names,
            ("project.pleand", first(&project, word)),
            &Meaning::BuiltIn(built_in),
        );
    }
}

#[test]
fn each_built_in_name() {
    let text = "let b = 1\nlet d = 1\nlet f = 1\nlet g = 1\n\
        let a: List<Option<Later<Records>>> = b\n\
        let c: (Text, Int, Decimal, Bool, Secret, OnDrift) = d\n\
        let e = [div(1, 2), rem(1, 2), round(f, 0), range(0, 1), secret(\"A\"), postgres(g), \
        Some(1), None, Fail, Revert, Ignore]";
    let names = names(&[("main.pleand", text)]);
    let types = [
        BuiltInType::List,
        BuiltInType::Option,
        BuiltInType::Later,
        BuiltInType::Records,
        BuiltInType::Text,
        BuiltInType::Int,
        BuiltInType::Decimal,
        BuiltInType::Bool,
        BuiltInType::Secret,
        BuiltInType::OnDrift,
    ]
    .map(BuiltIn::Type);
    let functions = [
        BuiltInFunction::Div,
        BuiltInFunction::Rem,
        BuiltInFunction::Round,
        BuiltInFunction::Range,
        BuiltInFunction::Secret,
        BuiltInFunction::Postgres,
    ]
    .map(BuiltIn::Function);
    let variants = [
        BuiltInVariant::Some,
        BuiltInVariant::None,
        BuiltInVariant::Fail,
        BuiltInVariant::Revert,
        BuiltInVariant::Ignore,
    ]
    .map(BuiltIn::Variant);
    let all: Vec<BuiltIn> = types.into_iter().chain(functions).chain(variants).collect();
    assert_eq!(all.len(), 21);
    for built_in in all {
        assert_meaning(
            &names,
            ("main.pleand", first(text, built_in.name())),
            &Meaning::BuiltIn(built_in),
        );
    }
}

#[test]
fn a_name_that_is_not_built_in() {
    for (text, word, says) in [
        ("let a = min(1, 2)", "min", "no name `min` is in reach"),
        (
            "let b = 1\nlet a: Map = b",
            "Map",
            "no type `Map` is in reach",
        ),
    ] {
        assert_faults(
            &[("main.pleand", text)],
            &[("main.pleand", Some(first(text, word)), says)],
        );
    }
}
