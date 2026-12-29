#![cfg(test)]

use pleand_evaluation::{Limits, Program};
use pleand_names::{names_of, ProjectFile};
use pleand_state::{project_of, Fault, FieldOfAThing, Project, Thing};
use pleand_syntax::{read, Span};
use pleand_types::{Field, Kind, Presence, Provider, TypeOfAField, TypeOfAProvider};

pub const MAIN: &str = "main.pleand";
pub const PROJECT: &str = "project.pleand";

pub const ENVIRONMENT: &str = r#"environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "m" }, more: cafe24::Shop { mall: "n" } }"#;

pub const TOPS: &str = "let tops = cafe24::Category { name: \"A\" }\n";

fn field(name: &str, ty: TypeOfAField, presence: Presence) -> Field {
    Field {
        name: name.to_owned(),
        ty,
        presence,
    }
}

fn required(name: &str, ty: TypeOfAField) -> Field {
    field(name, ty, Presence::Required)
}

fn thing(name: &str, fields: Vec<Field>) -> TypeOfAProvider {
    TypeOfAProvider {
        name: name.to_owned(),
        kind: Kind::Thing,
        fields,
    }
}

fn target(name: &str, field_of_its_account: &str) -> TypeOfAProvider {
    TypeOfAProvider {
        name: name.to_owned(),
        kind: Kind::Target,
        fields: vec![
            required(field_of_its_account, TypeOfAField::Text),
            field("app", TypeOfAField::Secret, Presence::Optional),
            field("place", TypeOfAField::Int, Presence::Optional),
            field("is_test", TypeOfAField::Bool, Presence::Optional),
        ],
    }
}

fn optional_thing(name: &str, ty: &str) -> Field {
    field(
        name,
        TypeOfAField::OfTheProvider(ty.to_owned()),
        Presence::Optional,
    )
}

fn providers() -> Vec<Provider> {
    vec![
        Provider {
            name: "cafe24".to_owned(),
            types: vec![
                target("Shop", "mall"),
                thing(
                    "Category",
                    vec![
                        required("name", TypeOfAField::Text),
                        optional_thing("parent", "Category"),
                    ],
                ),
                thing("Label", vec![required("name", TypeOfAField::Text)]),
                thing(
                    "Banner",
                    vec![
                        required("width", TypeOfAField::Int),
                        field("is_wide", TypeOfAField::Bool, Presence::Optional),
                        required("key", TypeOfAField::Secret),
                        required("title", TypeOfAField::Text),
                        required("note", TypeOfAField::Text),
                    ],
                ),
                thing(
                    "Product",
                    vec![
                        required("code", TypeOfAField::Text),
                        required("price", TypeOfAField::Int),
                        optional_thing("category", "Category"),
                        optional_thing("banner", "Banner"),
                        field("stock", TypeOfAField::Int, Presence::Optional),
                        field("display", TypeOfAField::Bool, Presence::Optional),
                        field("selling", TypeOfAField::Bool, Presence::Optional),
                    ],
                ),
            ],
        },
        Provider {
            name: "naver".to_owned(),
            types: vec![
                target("Store", "store"),
                thing("Item", vec![required("name", TypeOfAField::Text)]),
                thing(
                    "Product",
                    vec![
                        required("code", TypeOfAField::Text),
                        required("name", TypeOfAField::Text),
                        required("price", TypeOfAField::Int),
                    ],
                ),
            ],
        },
    ]
}

fn file_of(path: &str, text: &str) -> ProjectFile {
    ProjectFile {
        path: path.to_owned(),
        tree: read(text.as_bytes()).unwrap_or_else(|fault| panic!("{text} gave {fault}")),
    }
}

pub fn found(main: &str, project: &str) -> Result<Project, Vec<Fault>> {
    let files = [file_of(MAIN, main), file_of(PROJECT, project)];
    let providers = providers();
    let of_the_names: Vec<_> = providers
        .iter()
        .map(|provider| pleand_names::Provider {
            name: provider.name.clone(),
            types: provider.types.iter().map(|ty| ty.name.clone()).collect(),
        })
        .collect();
    let names = names_of(&files, &of_the_names).unwrap();
    assert_eq!(
        pleand_types::faults_of(&files, names.clone(), &providers),
        [],
        "{main}"
    );
    assert_eq!(
        pleand_recursion::faults_of(&files, names.clone()),
        [],
        "{main}"
    );
    let state = Program::of(&files, names, &providers)
        .evaluated(Limits::OF_A_PROJECT)
        .unwrap();
    project_of(state, PROJECT)
}

fn shown(thing: &Thing) -> String {
    let fields: Vec<String> = thing
        .fields
        .iter()
        .map(|(name, value)| match value {
            FieldOfAThing::Text(text) => format!("{name}: {text:?}"),
            FieldOfAThing::Int(number) => format!("{name}: {number}"),
            FieldOfAThing::Bool(value) => format!("{name}: {value}"),
            FieldOfAThing::Secret(secret) => format!("{name}: secret({secret:?})"),
            FieldOfAThing::Reference(address) => format!("{name}: {address}"),
        })
        .collect();
    format!(
        "{} {}::{} {{ {} }}",
        thing.address,
        thing.provider,
        thing.ty,
        fields.join(", ")
    )
}

pub fn things_in(main: &str) -> Vec<String> {
    found(main, ENVIRONMENT)
        .unwrap_or_else(|faults| panic!("{main} gave {faults:?}"))
        .things
        .iter()
        .map(shown)
        .collect()
}

pub fn assert_faults(main: &str, project: &str, expected: &[(&str, Option<Span>, &[&str])]) {
    let faults = found(main, project).err().unwrap_or_default();
    let places: Vec<(&str, Option<Span>)> = faults
        .iter()
        .map(|fault| (fault.file.as_str(), fault.span))
        .collect();
    let wanted: Vec<(&str, Option<Span>)> = expected
        .iter()
        .map(|(file, span, _)| (*file, *span))
        .collect();
    assert_eq!(places, wanted, "{main} and {project} gave {faults:?}");
    for (fault, (_, _, says)) in faults.iter().zip(expected) {
        let message = fault.to_string();
        for words in *says {
            assert!(message.contains(words), "{message:?} lacks {words:?}");
        }
    }
}

pub fn following(text: &str, lead: &str, part: &str) -> Option<Span> {
    let whole = format!("{lead}{part}");
    let count = text.matches(&whole).count();
    assert_eq!(count, 1, "{text:?} is to hold {whole:?} once");
    let start = text.find(&whole)? + lead.len();
    Some(Span {
        start,
        end: start + part.len(),
    })
}

pub fn product(code: &str, rest: &str) -> String {
    format!("cafe24::Product {{ code: \"{code}\", price: 1{rest} }}")
}
