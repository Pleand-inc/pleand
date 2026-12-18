use std::collections::HashSet;

use pleand_state::{Address, FieldOfAThing, Thing};
use pleand_syntax::{read_snapshot, WrittenAddress, WrittenThing, WrittenValue};

use crate::folder::Problem;
use crate::operation::written_fields;

pub const SNAPSHOT: &str = "snapshot";

pub(crate) fn written_snapshot(migration: &str, things: &[Thing]) -> String {
    let mut things: Vec<&Thing> = things.iter().collect();
    things.sort_by(|one, other| one.address.cmp(&other.address));
    let mut lines = vec![format!("{SNAPSHOT} {migration}"), String::new()];
    lines.extend(things.into_iter().map(|thing| {
        format!(
            "{} {}::{} {}",
            thing.address,
            thing.provider,
            thing.ty,
            written_fields(thing)
        )
    }));
    lines.push(String::new());
    lines.join("\n")
}

fn address_of(written: &WrittenAddress) -> Address {
    Address {
        target: written.target.clone(),
        name: written.name.clone(),
    }
}

fn addresses_of(things: &[WrittenThing]) -> Result<HashSet<Address>, Problem> {
    let mut addresses = HashSet::new();
    for thing in things {
        let address = address_of(&thing.address);
        if !addresses.insert(address.clone()) {
            return Err(Problem::AddressTwice {
                address,
                span: thing.address.span,
            });
        }
    }
    Ok(addresses)
}

fn field_of(value: WrittenValue, addresses: &HashSet<Address>) -> Result<FieldOfAThing, Problem> {
    Ok(match value {
        WrittenValue::Text(text) => FieldOfAThing::Text(text),
        WrittenValue::Int(number) => FieldOfAThing::Int(number),
        WrittenValue::Secret(name) => FieldOfAThing::Secret(name),
        WrittenValue::Reference(written) => {
            let address = address_of(&written);
            if !addresses.contains(&address) {
                return Err(Problem::ReferenceToNothing {
                    address,
                    span: written.span,
                });
            }
            FieldOfAThing::Reference(address)
        }
    })
}

fn thing_of(written: WrittenThing, addresses: &HashSet<Address>) -> Result<Thing, Problem> {
    let fields = written
        .fields
        .into_iter()
        .map(|field| Ok((field.name, field_of(field.value, addresses)?)))
        .collect::<Result<_, _>>()?;
    Ok(Thing {
        address: address_of(&written.address),
        provider: written.provider.text,
        ty: written.ty.text,
        fields,
    })
}

pub(crate) fn things_in(bytes: &[u8], last: Option<&str>) -> Result<Vec<Thing>, Problem> {
    let snapshot = read_snapshot(bytes).map_err(Problem::TextOfTheSnapshot)?;
    if last != Some(&snapshot.migration.text) {
        return Err(Problem::StateAfterAnotherMigration {
            named: snapshot.migration.text,
            span: snapshot.migration.span,
        });
    }
    let addresses = addresses_of(&snapshot.things)?;
    snapshot
        .things
        .into_iter()
        .map(|thing| thing_of(thing, &addresses))
        .collect()
}
