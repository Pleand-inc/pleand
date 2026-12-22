#![cfg(test)]

use pleand_migrations::{Answers, Rename};
use pleand_state::{Address, FieldOfAThing, Thing};
use pleand_syntax::{read_snapshot, WrittenAddress, WrittenValue};
use pleand_types::{Field, Kind, Presence, Provider, TypeOfAField, TypeOfAProvider};

fn field(name: &str, ty: TypeOfAField) -> Field {
    Field {
        name: name.to_owned(),
        ty,
        presence: Presence::Optional,
    }
}

fn reference(name: &str, ty: &str) -> Field {
    field(name, TypeOfAField::OfTheProvider(ty.to_owned()))
}

fn thing_of_a_provider(name: &str, fields: Vec<Field>) -> TypeOfAProvider {
    TypeOfAProvider {
        name: name.to_owned(),
        kind: Kind::Thing,
        fields,
    }
}

pub fn providers() -> Vec<Provider> {
    vec![
        Provider {
            name: "cafe24".to_owned(),
            types: vec![
                thing_of_a_provider(
                    "Category",
                    vec![
                        field("name", TypeOfAField::Text),
                        reference("parent", "Category"),
                        field("key", TypeOfAField::Secret),
                        field("place", TypeOfAField::Int),
                    ],
                ),
                thing_of_a_provider(
                    "Product",
                    vec![
                        field("code", TypeOfAField::Text),
                        field("name", TypeOfAField::Text),
                        field("price", TypeOfAField::Int),
                        reference("category", "Category"),
                        field("stock", TypeOfAField::Int),
                        field("display", TypeOfAField::Bool),
                        field("selling", TypeOfAField::Bool),
                        field("key", TypeOfAField::Secret),
                    ],
                ),
            ],
        },
        Provider {
            name: "naver".to_owned(),
            types: vec![
                thing_of_a_provider("Item", vec![field("name", TypeOfAField::Text)]),
                thing_of_a_provider(
                    "Product",
                    vec![
                        field("code", TypeOfAField::Text),
                        field("name", TypeOfAField::Text),
                        field("price", TypeOfAField::Int),
                    ],
                ),
            ],
        },
    ]
}

fn address_of(written: &WrittenAddress) -> Address {
    Address {
        target: written.target.clone(),
        name: written.name.clone(),
    }
}

fn field_of(value: WrittenValue) -> FieldOfAThing {
    match value {
        WrittenValue::Text(text) => FieldOfAThing::Text(text),
        WrittenValue::Int(number) => FieldOfAThing::Int(number),
        WrittenValue::Bool(value) => FieldOfAThing::Bool(value),
        WrittenValue::Secret(name) => FieldOfAThing::Secret(name),
        WrittenValue::Reference(address) => FieldOfAThing::Reference(address_of(&address)),
    }
}

pub fn things(lines: &[&str]) -> Vec<Thing> {
    let text = format!("snapshot 0001_test\n{}", lines.join("\n"));
    let snapshot = read_snapshot(text.as_bytes()).unwrap_or_else(|fault| {
        panic!("{text} gave {fault}");
    });
    snapshot
        .things
        .into_iter()
        .map(|thing| Thing {
            address: address_of(&thing.address),
            provider: thing.provider.text,
            ty: thing.ty.text,
            fields: thing
                .fields
                .into_iter()
                .map(|field| (field.name, field_of(field.value)))
                .collect(),
        })
        .collect()
}

pub fn address(written: &str) -> Address {
    let (target, name) = written.split_once('.').unwrap();
    Address {
        target: target.to_owned(),
        name: name.to_owned(),
    }
}

pub fn rename(from: &str, to: &str) -> Rename {
    Rename {
        from: address(from),
        to: address(to),
    }
}

pub fn agreed() -> Answers {
    Answers {
        deletions: true,
        ..Answers::default()
    }
}
