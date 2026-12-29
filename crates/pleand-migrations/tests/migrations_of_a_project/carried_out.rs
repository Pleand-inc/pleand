#![cfg(test)]

use std::collections::BTreeMap;

use pleand_migrations::{Answers, Difference, Open, Operation, ThingOfAMigration};
use pleand_state::{Address, FieldOfAThing, Thing};

use crate::differences::none_renamed;
use crate::helpers::{agreed, providers};
use crate::small_states::{each_reference_names_a_thing, no_thing_refers_to_itself, State};

fn with_the_new_address(thing: &Thing, from: &Address, to: &Address) -> Thing {
    let fields = thing
        .fields
        .iter()
        .map(|(name, field)| {
            let field = if *field == FieldOfAThing::Reference(from.clone()) {
                FieldOfAThing::Reference(to.clone())
            } else {
                field.clone()
            };
            (name.clone(), field)
        })
        .collect();
    Thing {
        address: if thing.address == *from {
            to.clone()
        } else {
            thing.address.clone()
        },
        fields,
        ..thing.clone()
    }
}

fn carried_out(state: &State, operation: &Operation) -> State {
    let mut next = state.clone();
    match operation {
        Operation::Rename { from, to } => {
            assert!(state.contains_key(from) && !state.contains_key(to));
            next = state
                .values()
                .map(|thing| with_the_new_address(thing, from, to))
                .map(|thing| (thing.address.clone(), thing))
                .collect();
        }
        Operation::Create(thing) => {
            let made = Thing {
                address: thing.address.clone(),
                provider: "cafe24".to_owned(),
                ty: thing.ty.clone(),
                fields: thing.fields.clone(),
            };
            assert!(next.insert(made.address.clone(), made).is_none());
        }
        Operation::Update { address, changes } => {
            let thing = next.get_mut(address).unwrap();
            let mut fields: BTreeMap<String, FieldOfAThing> = thing.fields.drain(..).collect();
            for change in changes {
                assert_eq!(fields.remove(&change.field), change.before);
                fields.extend(
                    change
                        .after
                        .clone()
                        .map(|value| (change.field.clone(), value)),
                );
            }
            thing.fields = fields.into_iter().collect();
        }
        Operation::Delete(thing) => {
            let deleted = next.remove(&thing.address).unwrap();
            assert_eq!(ThingOfAMigration::from(&deleted), *thing);
        }
    }
    next
}

pub fn assert_that_the_operations_lead_from(before: &State, after: &State) -> usize {
    let things_of = |state: &State| state.values().cloned().collect();
    let difference =
        Difference::between(things_of(before), things_of(after), &providers()).unwrap();
    let mut answers = vec![none_renamed()];
    if let Err(Open::Questions(questions)) = difference.operations(&agreed()) {
        answers.push(Answers {
            renames: questions.renames,
            ..agreed()
        });
    }
    for answer in &answers {
        let mut state = before.clone();
        for operation in difference.operations(answer).unwrap() {
            state = carried_out(&state, &operation);
            assert!(
                each_reference_names_a_thing(&state) && no_thing_refers_to_itself(&state),
                "{before:?} to {after:?}: {operation} gave {state:?}"
            );
        }
        assert_eq!(state, *after);
    }
    answers.len()
}
