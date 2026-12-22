#![cfg(test)]

use pleand_migrations::{Folder, Operation, Past, Rename};
use pleand_state::{Address, FieldOfAThing, Thing};

use crate::fields::with_the_fields_in_order;
use crate::helpers::address;
use crate::histories::{next, operations_of, past_of, plan_after_the_first};
use crate::service::Service;

type State = Vec<Thing>;
pub type Fields = Vec<(String, FieldOfAThing)>;

pub struct Family {
    pub addresses: &'static [&'static str],
    pub contents: fn(&str) -> Vec<Fields>,
    pub length: usize,
}

pub struct History {
    folders: Vec<Folder>,
    at_the_start: Service,
    one_by_one: Service,
    migrations: Vec<Vec<Operation>>,
    last: State,
}

fn parent_of(thing: &Thing) -> Option<&Address> {
    thing.fields.iter().find_map(|(_, field)| match field {
        FieldOfAThing::Reference(parent) => Some(parent),
        FieldOfAThing::Text(_)
        | FieldOfAThing::Int(_)
        | FieldOfAThing::Bool(_)
        | FieldOfAThing::Secret(_) => None,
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

    pub fn count_of_the_histories_that(&self, hold: fn(&History)) -> usize {
        let states = self.states();
        let counts = std::thread::scope(|scope| {
            let workers: Vec<_> = states
                .iter()
                .map(|start| {
                    scope.spawn(|| self.count_from(&History::from(start), (&states, hold)))
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect::<Vec<usize>>()
        });
        counts.into_iter().sum()
    }

    fn count_from(&self, history: &History, (states, hold): (&[State], fn(&History))) -> usize {
        if history.migrations.len() == self.length {
            hold(history);
            return 1;
        }
        states
            .iter()
            .flat_map(|state| {
                renames_between(&history.last, state)
                    .into_iter()
                    .map(move |renames| (state, renames))
            })
            .map(|(state, renames)| self.count_from(&history.with(state, renames), (states, hold)))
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
    fn from(start: &State) -> Self {
        Self {
            folders: vec![next(&Folder::default(), start.clone(), Vec::new()).folder],
            at_the_start: Service::with(start),
            one_by_one: Service::with(start),
            migrations: Vec::new(),
            last: start.clone(),
        }
    }

    fn folder(&self) -> &Folder {
        self.folders.last().unwrap()
    }

    fn with(&self, state: &State, renames: Vec<Rename>) -> Self {
        let written = next(self.folder(), state.clone(), renames);
        let mut one_by_one = self.one_by_one.clone();
        one_by_one.carry_out(&written.operations);
        Self {
            folders: [self.folders.as_slice(), &[written.folder]].concat(),
            at_the_start: self.at_the_start.clone(),
            one_by_one,
            migrations: [self.migrations.as_slice(), &[written.operations]].concat(),
            last: state.clone(),
        }
    }

    pub fn pasts(&self) -> Vec<Past> {
        self.folders.iter().map(past_of).collect()
    }

    pub fn assert_that_folding_gives_the_same(&self) {
        let mut folded = self.at_the_start.clone();
        let plan = plan_after_the_first(self.folder());
        for step in &plan.steps {
            folded.carry_out(&operations_of(step));
        }
        let operations: Vec<Operation> = plan.operations().cloned().collect();
        let shown = || format!("{:?} gave {operations:?}", self.migrations);
        assert_eq!(folded.shown(), self.one_by_one.shown(), "{}", shown());
        let count_of_the_sent = |operations: &[Operation]| {
            operations
                .iter()
                .filter(|operation| operation.is_sent())
                .count()
        };
        let written = self.migrations.concat();
        assert!(operations.len() <= written.len(), "{}", shown());
        assert!(
            count_of_the_sent(&operations) <= count_of_the_sent(&written),
            "{}",
            shown()
        );
    }

    pub fn assert_that_each_migration_is_a_step(&self) {
        let pasts = self.pasts();
        for (pair, written) in pasts.windows(2).zip(&self.migrations) {
            let [before, past] = pair else {
                panic!("a window of two pasts");
            };
            let standing = past.standing_after(before.name_of_the_last()).unwrap();
            let in_order = |operations: &[Operation]| -> Vec<Operation> {
                operations.iter().map(with_the_fields_in_order).collect()
            };
            let steps: Vec<Vec<Operation>> = past
                .plan_from(&standing)
                .steps
                .iter()
                .map(|step| in_order(&operations_of(step)))
                .collect();
            assert_eq!(steps, [in_order(written)]);
        }
    }
}
