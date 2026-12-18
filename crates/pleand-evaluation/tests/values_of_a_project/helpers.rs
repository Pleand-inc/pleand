#![cfg(test)]

use pleand_evaluation::{Block, Fault, Limits, Program, State, Value, Values};
use pleand_names::{names_of, ProjectFile};
use pleand_syntax::{read, Placed, Span};
use pleand_types::{Field, Kind, Presence, Provider, TypeOfAField, TypeOfAProvider};

pub const MAIN: &str = "main.pleand";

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
        tree: read(text.as_bytes())
            .unwrap_or_else(|fault| panic!("{path} with {text} has a fault of its text: {fault}")),
    }
}

pub fn program_of(files: &[(&str, &str)]) -> (Program, Vec<pleand_recursion::Fault>) {
    let trees: Vec<ProjectFile> = files
        .iter()
        .map(|(path, text)| file_of(path, text))
        .collect();
    let providers = [cafe24()];
    let names = names_of(&trees, &[names_of_the_types(&providers[0])])
        .unwrap_or_else(|faults| panic!("{files:?} has faults of its names: {faults:?}"));
    let of_the_types = pleand_types::faults_of(&trees, names.clone(), &providers);
    assert!(of_the_types.is_empty(), "{files:?} gave {of_the_types:?}");
    let of_the_recursion = pleand_recursion::faults_of(&trees, names.clone());
    (Program::of(&trees, names, &providers), of_the_recursion)
}

pub fn evaluated_within(limits: Limits, files: &[(&str, &str)]) -> Result<State, Vec<Fault>> {
    let (program, of_the_recursion) = program_of(files);
    assert!(
        of_the_recursion.is_empty(),
        "{files:?} gave {of_the_recursion:?}"
    );
    program.evaluated(limits)
}

pub fn evaluated(files: &[(&str, &str)]) -> Result<State, Vec<Fault>> {
    evaluated_within(Limits::OF_A_PROJECT, files)
}

pub fn state_of(files: &[(&str, &str)]) -> State {
    evaluated(files).unwrap_or_else(|faults| panic!("{files:?} gave {faults:?}"))
}

fn all_shown(values: &Values, parts: &[Value]) -> String {
    parts
        .iter()
        .map(|part| shown(values, *part))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn shown(values: &Values, value: Value) -> String {
    match value {
        Value::Int(number) => number.to_string(),
        Value::Decimal(number) => format!("{number}"),
        Value::Bool(value) => value.to_string(),
        Value::Text(text) => format!("{:?}", values.text(text)),
        Value::List(parts) => format!("[{}]", all_shown(values, values.parts(parts))),
        Value::Tuple(parts) => format!("({})", all_shown(values, values.parts(parts))),
        Value::Variant { variant, start } => {
            let (name, parts) = values.variant(variant, start);
            if parts.is_empty() {
                name.to_owned()
            } else {
                format!("{name}({})", all_shown(values, parts))
            }
        }
        Value::Record { ty, start } => {
            let (name, fields) = values.record(ty, start);
            let fields: Vec<String> = fields
                .iter()
                .map(|(name, value)| format!("{name}: {}", shown(values, *value)))
                .collect();
            format!("{name} {{ {} }}", fields.join(", "))
        }
        Value::Function { .. } => "a function".to_owned(),
        Value::Secret(name) => format!("secret({:?})", values.text(name)),
        Value::Records(name) => format!("postgres(secret({:?}))", values.text(name)),
        Value::Later { thing, field } => {
            let (thing, name) = values.later(thing, field);
            format!("{name} of {}", shown(values, thing))
        }
        Value::LeftOut => "left out".to_owned(),
    }
}

pub fn assert_values_of(files: &[(&str, &str)], expected: &[(&str, &str)]) {
    let state = state_of(files);
    for (name, value) in expected {
        let found: Vec<String> = state
            .lets
            .iter()
            .filter(|found| found.file == MAIN && found.name == *name)
            .map(|found| shown(&state.values, found.value))
            .collect();
        assert_eq!(found, [*value], "the value of {name} in {files:?}");
    }
}

pub fn assert_values(text: &str, expected: &[(&str, &str)]) {
    assert_values_of(&[(MAIN, text)], expected);
}

pub fn assert_no_fault(files: &[(&str, &str)]) {
    state_of(files);
}

pub fn entries_of(state: &State, blocks: &[Block]) -> Vec<(String, Vec<(String, String)>)> {
    blocks
        .iter()
        .map(|block| {
            let entries = block
                .entries
                .iter()
                .map(|entry| (entry.name.clone(), shown(&state.values, entry.value)))
                .collect();
            (block.name.clone(), entries)
        })
        .collect()
}

pub fn written(blocks: &[(&str, &[(&str, &str)])]) -> Vec<(String, Vec<(String, String)>)> {
    blocks
        .iter()
        .map(|(name, entries)| {
            let entries = entries
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect();
            ((*name).to_owned(), entries)
        })
        .collect()
}

pub fn faults_in(files: &[(&str, &str)]) -> Vec<Fault> {
    evaluated(files).map_or_else(
        |faults| faults,
        |_| panic!("{files:?} was evaluated without a fault"),
    )
}

pub fn assert_faults(files: &[(&str, &str)], expected: &[(&str, Span, &[&str])]) {
    let found = faults_in(files);
    let places: Vec<(&str, Option<Span>)> = found
        .iter()
        .map(|fault| (fault.file.as_str(), Placed::span(fault)))
        .collect();
    let wanted: Vec<(&str, Option<Span>)> = expected
        .iter()
        .map(|(file, span, _)| (*file, Some(*span)))
        .collect();
    assert_eq!(places, wanted, "{files:?} gave {found:?}");
    for (fault, (_, _, says)) in found.iter().zip(expected) {
        let message = fault.to_string();
        for words in *says {
            assert!(
                message.contains(words),
                "{files:?} gave the message {message:?}, which does not say {words:?}"
            );
        }
    }
}

pub fn assert_the_fault_says(text: &str, words: &str) {
    let found = faults_in(&[(MAIN, text)]);
    assert_eq!(found.len(), 1, "{text} gave {found:?}");
    let message = found[0].to_string();
    assert!(message.contains(words), "{text} gave {message:?}");
}

pub fn assert_one_fault(text: &str, span: Span, says: &[&str]) {
    assert_faults(&[(MAIN, text)], &[(MAIN, span, says)]);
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

pub fn lines(start: &str, line: impl Fn(usize, usize) -> String) -> String {
    (1..=60).fold(start.to_owned(), |text, number| {
        format!("{text}\n{}", line(number, number - 1))
    })
}

pub fn pairs_that_double(name: &str) -> String {
    lines(&format!("let {name}0 = (1, 1)"), |number, before| {
        format!("let {name}{number} = ({name}{before}, {name}{before})")
    })
}
