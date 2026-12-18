#![cfg(test)]

use pleand_names::{names_of, ProjectFile};
use pleand_syntax::{read, Placed, Span};
use pleand_types::{
    faults_of, Fault, Field, Kind, Presence, Provider, TypeOfAField, TypeOfAProvider,
};

fn field(name: &str, ty: TypeOfAField, presence: Presence) -> Field {
    Field {
        name: name.to_owned(),
        ty,
        presence,
    }
}

fn type_of_cafe24(name: &str, kind: Kind, fields: Vec<Field>) -> TypeOfAProvider {
    TypeOfAProvider {
        name: name.to_owned(),
        kind,
        fields,
    }
}

fn cafe24() -> Provider {
    let category = TypeOfAField::OfTheProvider("Category".to_owned());
    Provider {
        name: "cafe24".to_owned(),
        types: vec![
            type_of_cafe24(
                "Shop",
                Kind::Target,
                vec![
                    field("mall", TypeOfAField::Text, Presence::Required),
                    field("app", TypeOfAField::Secret, Presence::Required),
                ],
            ),
            type_of_cafe24(
                "Category",
                Kind::Thing,
                vec![
                    field("name", TypeOfAField::Text, Presence::Required),
                    field("number", TypeOfAField::Int, Presence::Assigned),
                ],
            ),
            type_of_cafe24(
                "Product",
                Kind::Thing,
                vec![
                    field("code", TypeOfAField::Text, Presence::Required),
                    field("name", TypeOfAField::Text, Presence::Required),
                    field("price", TypeOfAField::Int, Presence::Required),
                    field("category", category, Presence::Optional),
                    field("stock", TypeOfAField::Int, Presence::Optional),
                    field("number", TypeOfAField::Int, Presence::Assigned),
                ],
            ),
        ],
    }
}

fn names_of_the_types(provider: &Provider) -> pleand_names::Provider {
    pleand_names::Provider {
        name: provider.name.clone(),
        types: provider.types.iter().map(|ty| ty.name.clone()).collect(),
    }
}

fn file_of(path: &str, text: &str) -> ProjectFile {
    ProjectFile {
        path: path.to_owned(),
        tree: read(text.as_bytes()).unwrap_or_else(|fault| {
            panic!("{path} with {text:?} has a fault of its text: {fault}")
        }),
    }
}

pub fn faults(files: &[(&str, &str)]) -> Vec<Fault> {
    let provider = cafe24();
    let trees: Vec<ProjectFile> = files
        .iter()
        .map(|(path, text)| file_of(path, text))
        .collect();
    let names = names_of(&trees, &[names_of_the_types(&provider)])
        .unwrap_or_else(|faults| panic!("{files:?} has faults of its names: {faults:?}"));
    faults_of(&trees, names, &[provider])
}

pub fn with(given: &str, item: &str) -> String {
    format!("{given}\n{item}")
}

pub fn following(text: &str, lead: &str, part: &str) -> Span {
    let whole = format!("{lead}{part}");
    let found: Vec<usize> = text
        .match_indices(&whole)
        .map(|(start, _)| start + lead.len())
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{text:?} is to hold {whole:?} once, so that the place of {part:?} is sure"
    );
    Span {
        start: found[0],
        end: found[0] + part.len(),
    }
}

pub fn only(text: &str, part: &str) -> Span {
    following(text, "", part)
}

pub fn assert_no_fault(files: &[(&str, &str)]) {
    let found = faults(files);
    assert!(
        found.is_empty(),
        "{files:?} gave {found:?} in place of no fault"
    );
}

pub fn assert_faults(files: &[(&str, &str)], expected: &[(&str, Span, &[&str])]) {
    let found = faults(files);
    assert_eq!(
        found.len(),
        expected.len(),
        "{files:?} gave {found:?} in place of {expected:?}"
    );
    for (fault, (file, span, says)) in found.iter().zip(expected) {
        assert_eq!(
            (fault.file.as_str(), fault.span),
            (*file, *span),
            "{files:?} gave {found:?} in place of {expected:?}"
        );
        assert_eq!(Placed::span(fault), Some(*span));
        let message = fault.to_string();
        for words in *says {
            assert!(
                message.contains(words),
                "{files:?} gave the message {message:?}, which does not say {words:?}"
            );
        }
    }
}

pub fn assert_one_fault(text: &str, span: Span, says: &[&str]) {
    assert_faults(&[("main.pleand", text)], &[("main.pleand", span, says)]);
}
