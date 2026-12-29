#![cfg(test)]

use std::collections::{BTreeMap, HashSet};

use pleand_state::{Address, FieldOfAThing, Thing};

use crate::helpers::address;

pub type State = BTreeMap<Address, Thing>;

const ADDRESSES: [&str; 3] = ["shop.a", "shop.b", "shop.c"];

fn parent_of(thing: &Thing) -> Option<&Address> {
    thing.fields.iter().find_map(|(_, field)| match field {
        FieldOfAThing::Reference(parent) => Some(parent),
        FieldOfAThing::Text(_)
        | FieldOfAThing::Int(_)
        | FieldOfAThing::Bool(_)
        | FieldOfAThing::Secret(_) => None,
    })
}

pub fn each_reference_names_a_thing(state: &State) -> bool {
    state
        .values()
        .filter_map(parent_of)
        .all(|parent| state.contains_key(parent))
}

pub fn no_thing_refers_to_itself(state: &State) -> bool {
    state.values().all(|thing| {
        let mut above = parent_of(thing);
        for _ in state {
            above = above
                .and_then(|parent| state.get(parent))
                .and_then(parent_of);
        }
        above.is_none()
    })
}

fn content_of(state: &State, thing: &Thing) -> String {
    let above = parent_of(thing)
        .and_then(|parent| state.get(parent))
        .map(|parent| content_of(state, parent));
    format!("{:?} below {above:?}", thing.fields.first())
}

fn holds_no_two_equal_things(state: &State) -> bool {
    let contents: HashSet<String> = state
        .values()
        .map(|thing| content_of(state, thing))
        .collect();
    contents.len() == state.len()
}

fn things_at(place: &str) -> Vec<Thing> {
    let mut things = Vec::new();
    for name in ["A", "B"] {
        let named = ("name".to_owned(), FieldOfAThing::Text(name.to_owned()));
        let others = ADDRESSES.into_iter().filter(|other| *other != place);
        let parents = others.map(|other| {
            let parent = FieldOfAThing::Reference(address(other));
            vec![named.clone(), ("parent".to_owned(), parent)]
        });
        for fields in parents.chain([vec![named.clone()]]) {
            things.push(Thing {
                address: address(place),
                provider: "cafe24".to_owned(),
                ty: "Category".to_owned(),
                fields,
            });
        }
    }
    things
}

pub fn small_states() -> Vec<State> {
    let mut states = vec![State::new()];
    for place in ADDRESSES {
        let with_a_thing: Vec<State> = states
            .iter()
            .flat_map(|state| {
                things_at(place).into_iter().map(|thing| {
                    let mut next = state.clone();
                    next.insert(thing.address.clone(), thing);
                    next
                })
            })
            .collect();
        states.extend(with_a_thing);
    }
    states.retain(|state| {
        each_reference_names_a_thing(state)
            && no_thing_refers_to_itself(state)
            && holds_no_two_equal_things(state)
    });
    states
}
