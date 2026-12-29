use std::collections::HashMap;

use pleand_state::{Address, FieldOfAThing, Thing};
use pleand_types::Provider;

use crate::operation::Change;

pub(crate) struct FieldsOfTheTypes {
    names: HashMap<(String, String), Vec<String>>,
}

pub(crate) fn references_of(thing: &Thing) -> impl Iterator<Item = &Address> {
    thing.fields.iter().filter_map(|(_, field)| match field {
        FieldOfAThing::Reference(address) => Some(address),
        FieldOfAThing::Text(_)
        | FieldOfAThing::Int(_)
        | FieldOfAThing::Bool(_)
        | FieldOfAThing::Secret(_) => None,
    })
}

pub(crate) fn with_each_reference(
    thing: &Thing,
    address_of: impl Fn(&Address) -> Option<Address>,
) -> Option<Vec<(String, FieldOfAThing)>> {
    thing
        .fields
        .iter()
        .map(|(name, field)| {
            let field = match field {
                FieldOfAThing::Reference(address) => FieldOfAThing::Reference(address_of(address)?),
                FieldOfAThing::Text(_)
                | FieldOfAThing::Int(_)
                | FieldOfAThing::Bool(_)
                | FieldOfAThing::Secret(_) => field.clone(),
            };
            Some((name.clone(), field))
        })
        .collect()
}

pub(crate) fn value_in(fields: &[(String, FieldOfAThing)], wanted: &str) -> Option<FieldOfAThing> {
    fields
        .iter()
        .find(|(name, _)| name == wanted)
        .map(|(_, field)| field.clone())
}

impl FieldsOfTheTypes {
    pub(crate) fn of(providers: &[Provider]) -> Self {
        let names = providers
            .iter()
            .flat_map(|provider| {
                provider.types.iter().map(|ty| {
                    let names = ty.fields.iter().map(|field| field.name.clone()).collect();
                    ((provider.name.clone(), ty.name.clone()), names)
                })
            })
            .collect();
        Self { names }
    }

    fn names_of(&self, thing: &Thing) -> &[String] {
        self.names
            .get(&(thing.provider.clone(), thing.ty.clone()))
            .map_or(&[], Vec::as_slice)
    }

    pub(crate) fn in_their_order(&self, mut thing: Thing) -> Thing {
        let order = self.names_of(&thing).to_vec();
        thing.fields.sort_by_key(|(name, _)| {
            order
                .iter()
                .position(|other| other == name)
                .unwrap_or(order.len())
        });
        thing
    }

    pub(crate) fn changes_between(&self, before: &Thing, after: &Thing) -> Vec<Change> {
        let of_the_type = self.names_of(after);
        let of_no_type = before
            .fields
            .iter()
            .map(|(name, _)| name)
            .filter(|name| !of_the_type.contains(name));
        of_the_type
            .iter()
            .chain(of_no_type)
            .map(|name| Change {
                field: name.clone(),
                before: value_in(&before.fields, name),
                after: value_in(&after.fields, name),
            })
            .filter(|change| change.before != change.after)
            .collect()
    }
}
