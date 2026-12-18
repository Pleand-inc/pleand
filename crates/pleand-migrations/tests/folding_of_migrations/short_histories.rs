#![cfg(test)]

use pleand_migrations::{Folder, Operation, Rename};
use pleand_state::{Address, FieldOfAThing, Thing};

use crate::helpers::address;
use crate::histories::{next, plan_after_the_first};
use crate::service::Service;

type State = Vec<Thing>;
pub type Fields = Vec<(String, FieldOfAThing)>;

pub struct Family {
    pub addresses: &'static [&'static str],
    pub contents: fn(&str) -> Vec<Fields>,
    pub length: usize,
}

struct History {
    folder: Folder,
    at_the_start: Service,
    one_by_one: Service,
    operations: Vec<Operation>,
    last: State,
    length: usize,
}

fn parent_of(thing: &Thing) -> Option<&Address> {
    thing.fields.iter().find_map(|(_, field)| match field {
        FieldOfAThing::Reference(parent) => Some(parent),
        FieldOfAThing::Text(_) | FieldOfAThing::Int(_) | FieldOfAThing::Secret(_) => None,
    })
}

fn ends_above(state: &State, thing: &Thing) -> bool {
    let mut above = parent_of(thing);
    for _ in 0..=state.len() {
        let Some(address) = above else {
            return true;
        };
        let Some(parent) = state.iter().find(|other| other.address == *address) else {
            return false;
        };
        above = parent_of(parent);
    }
    false
}

fn is_sound(state: &State) -> bool {
    state.iter().all(|thing| ends_above(state, thing))
}

impl Family {
    fn states(&self) -> Vec<State> {
        let mut states = vec![State::new()];
        for place in self.addresses {
            let with_a_thing: Vec<State> = states
                .iter()
                .flat_map(|state| {
                    (self.contents)(place).into_iter().map(|fields| {
                        let thing = Thing {
                            address: address(place),
                            provider: "cafe24".to_owned(),
                            ty: "Category".to_owned(),
                            fields,
                        };
                        [state.as_slice(), &[thing]].concat()
                    })
                })
                .collect();
            states.extend(with_a_thing);
        }
        states.retain(is_sound);
        states
    }

    pub fn count_of_the_histories_that_hold(&self) -> usize {
        let states = self.states();
        let counts = std::thread::scope(|scope| {
            let workers: Vec<_> = states
                .iter()
                .map(|start| scope.spawn(|| self.hold_from(start, &states)))
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect::<Vec<usize>>()
        });
        counts.into_iter().sum()
    }

    fn hold_from(&self, start: &State, states: &[State]) -> usize {
        let history = History {
            folder: next(&Folder::default(), start.clone(), Vec::new()).folder,
            at_the_start: Service::with(start),
            one_by_one: Service::with(start),
            operations: Vec::new(),
            last: start.clone(),
            length: 0,
        };
        self.hold_after(&history, states)
    }

    fn hold_after(&self, history: &History, states: &[State]) -> usize {
        if history.length == self.length {
            history.assert_that_folding_gives_the_same();
            return 1;
        }
        states
            .iter()
            .flat_map(|state| {
                renames_between(&history.last, state)
                    .into_iter()
                    .map(move |renames| (state, renames))
            })
            .map(|(state, renames)| self.hold_after(&history.with(state, renames), states))
            .sum()
    }
}

fn renames_between(before: &State, after: &State) -> Vec<Vec<Rename>> {
    let only_in = |one: &State, other: &State| -> Vec<Address> {
        one.iter()
            .map(|thing| thing.address.clone())
            .filter(|address| other.iter().all(|thing| thing.address != *address))
            .collect()
    };
    let new = only_in(after, before);
    let mut choices: Vec<Vec<Rename>> = vec![Vec::new()];
    for from in only_in(before, after) {
        let with_one_more: Vec<Vec<Rename>> = choices
            .iter()
            .flat_map(|chosen| {
                new.iter()
                    .filter(|to| chosen.iter().all(|rename| rename.to != **to))
                    .map(|to| {
                        let rename = Rename {
                            from: from.clone(),
                            to: to.clone(),
                        };
                        [chosen.as_slice(), &[rename]].concat()
                    })
            })
            .collect();
        choices.extend(with_one_more);
    }
    choices
}

impl History {
    fn with(&self, state: &State, renames: Vec<Rename>) -> Self {
        let written = next(&self.folder, state.clone(), renames);
        let mut one_by_one = self.one_by_one.clone();
        one_by_one.carry_out(&written.operations);
        Self {
            folder: written.folder,
            at_the_start: self.at_the_start.clone(),
            one_by_one,
            operations: [self.operations.as_slice(), &written.operations].concat(),
            last: state.clone(),
            length: self.length + 1,
        }
    }

    fn assert_that_folding_gives_the_same(&self) {
        let mut folded = self.at_the_start.clone();
        let plan = plan_after_the_first(&self.folder);
        for step in &plan.steps {
            folded.carry_out(step);
        }
        let shown = || format!("{:?} gave {:?}", self.operations, plan.steps);
        assert_eq!(folded.shown(), self.one_by_one.shown(), "{}", shown());
        let count_of_the_sent = |operations: &[Operation]| {
            operations
                .iter()
                .filter(|operation| operation.is_sent())
                .count()
        };
        let operations = plan.steps.concat();
        assert!(operations.len() <= self.operations.len(), "{}", shown());
        assert!(
            count_of_the_sent(&operations) <= count_of_the_sent(&self.operations),
            "{}",
            shown()
        );
    }
}
