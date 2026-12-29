use std::collections::{HashMap, HashSet};
use std::fmt;

use pleand_state::{Address, Thing};
use pleand_syntax::{Placed, Span};
use pleand_types::Provider;

use crate::answers::{Answers, Open, Questions, Rename};
use crate::fields::{references_of, with_each_reference, FieldsOfTheTypes};
use crate::operation::{Operation, ThingOfAMigration};
use crate::order::each_after_what_goes_first;
use crate::renames::Renames;

struct Things {
    list: Vec<Thing>,
    places: HashMap<Address, usize>,
}

pub struct Difference {
    before: Things,
    after: Things,
    fields: FieldsOfTheTypes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaultOfTheState {
    OtherType {
        address: Address,
        before: String,
        after: String,
    },
    OtherProvider {
        target: String,
        before: String,
        after: String,
    },
}

impl fmt::Display for FaultOfTheState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OtherType {
                address,
                before,
                after,
            } => write!(
                formatter,
                "`{address}` is a `{before}` in the migrations and a `{after}` now, and a thing of another type gets another name"
            ),
            Self::OtherProvider {
                target,
                before,
                after,
            } => write!(
                formatter,
                "the things of `{target}` are of `{before}` in the migrations and of `{after}` now, and things of another provider get a block of another name"
            ),
        }
    }
}

impl Placed for FaultOfTheState {
    fn span(&self) -> Option<Span> {
        None
    }
}

impl Things {
    fn of(list: Vec<Thing>) -> Self {
        let places = list
            .iter()
            .enumerate()
            .map(|(place, thing)| (thing.address.clone(), place))
            .collect();
        Self { list, places }
    }

    fn at(&self, address: &Address) -> Option<&Thing> {
        self.places
            .get(address)
            .and_then(|place| self.list.get(*place))
    }

    fn places_of_the_references(&self) -> Vec<Vec<usize>> {
        self.list
            .iter()
            .map(|thing| {
                references_of(thing)
                    .filter_map(|address| self.places.get(address).copied())
                    .collect()
            })
            .collect()
    }

    fn places_of_the_referring(&self) -> Vec<Vec<usize>> {
        let mut referring = vec![Vec::new(); self.list.len()];
        for (place, references) in self.places_of_the_references().into_iter().enumerate() {
            for reference in references {
                if let Some(places) = referring.get_mut(reference) {
                    places.push(place);
                }
            }
        }
        referring
    }

    fn in_the_order_of(&self, goes_first: &[Vec<usize>]) -> Vec<&Thing> {
        each_after_what_goes_first(goes_first)
            .into_iter()
            .filter_map(|place| self.list.get(place))
            .collect()
    }

    fn after_what_they_refer_to(&self) -> Vec<&Thing> {
        self.in_the_order_of(&self.places_of_the_references())
    }

    fn after_what_refers_to_them(&self) -> Vec<&Thing> {
        self.in_the_order_of(&self.places_of_the_referring())
    }
}

fn faults_between(before: &Things, after: &Things) -> Vec<FaultOfTheState> {
    let mut providers = HashMap::new();
    for thing in &before.list {
        providers
            .entry(&thing.address.target)
            .or_insert(&thing.provider);
    }
    let mut told = HashSet::new();
    let mut faults = Vec::new();
    for thing in &after.list {
        let target = &thing.address.target;
        if let Some(provider) = providers
            .get(target)
            .filter(|provider| **provider != &thing.provider)
        {
            if told.insert(target) {
                faults.push(FaultOfTheState::OtherProvider {
                    target: target.clone(),
                    before: (*provider).clone(),
                    after: thing.provider.clone(),
                });
            }
            continue;
        }
        if let Some(old) = before.at(&thing.address).filter(|old| old.ty != thing.ty) {
            faults.push(FaultOfTheState::OtherType {
                address: thing.address.clone(),
                before: old.ty.clone(),
                after: thing.ty.clone(),
            });
        }
    }
    faults
}

impl Difference {
    pub fn between(
        before: Vec<Thing>,
        after: Vec<Thing>,
        providers: &[Provider],
    ) -> Result<Self, Vec<FaultOfTheState>> {
        let fields = FieldsOfTheTypes::of(providers);
        let mut before: Vec<Thing> = before
            .into_iter()
            .map(|thing| fields.in_their_order(thing))
            .collect();
        before.sort_by(|one, other| one.address.cmp(&other.address));
        let after = after
            .into_iter()
            .map(|thing| fields.in_their_order(thing))
            .collect();
        let before = Things::of(before);
        let after = Things::of(after);
        let faults = faults_between(&before, &after);
        if faults.is_empty() {
            Ok(Self {
                before,
                after,
                fields,
            })
        } else {
            Err(faults)
        }
    }

    pub(crate) fn before(&self, address: &Address) -> Option<&Thing> {
        self.before.at(address)
    }

    pub(crate) fn after(&self, address: &Address) -> Option<&Thing> {
        self.after.at(address)
    }

    #[must_use]
    pub fn things_after(&self) -> &[Thing] {
        &self.after.list
    }

    pub(crate) fn gone(&self) -> impl Iterator<Item = &Thing> {
        self.before
            .list
            .iter()
            .filter(|thing| self.after(&thing.address).is_none())
    }

    pub(crate) fn new_things(&self) -> impl Iterator<Item = &Thing> {
        self.after
            .after_what_they_refer_to()
            .into_iter()
            .filter(|thing| self.before(&thing.address).is_none())
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.operations_after(&Renames::default()).is_empty()
    }

    pub fn operations(&self, answers: &Answers) -> Result<Vec<Operation>, Open> {
        let renames = Renames::named(self, &answers.renames).map_err(Open::Refused)?;
        let questions = self.questions_beside(&renames, answers);
        if questions == Questions::default() {
            Ok(self.operations_after(&renames))
        } else {
            Err(Open::Questions(questions))
        }
    }

    fn questions_beside(&self, renames: &Renames, answers: &Answers) -> Questions {
        let pairs = if answers.no_other_rename {
            Renames::default()
        } else {
            renames.equal_pairs_beside_them(self)
        };
        let deletions = if answers.deletions {
            Vec::new()
        } else {
            self.gone()
                .map(|thing| &thing.address)
                .filter(|address| !renames.holds_the_old(address) && !pairs.holds_the_old(address))
                .cloned()
                .collect()
        };
        Questions {
            renames: pairs
                .in_order()
                .map(|(from, to)| Rename {
                    from: from.clone(),
                    to: to.clone(),
                })
                .collect(),
            deletions,
        }
    }

    fn things_before_with(&self, renames: &Renames) -> Things {
        let list = self
            .before
            .list
            .iter()
            .filter_map(|thing| {
                let fields =
                    with_each_reference(thing, |address| Some(renames.after_them(address)))?;
                Some(Thing {
                    address: renames.after_them(&thing.address),
                    provider: thing.provider.clone(),
                    ty: thing.ty.clone(),
                    fields,
                })
            })
            .collect();
        Things::of(list)
    }

    fn operations_after(&self, renames: &Renames) -> Vec<Operation> {
        let before = self.things_before_with(renames);
        let mut operations: Vec<Operation> = renames
            .in_order()
            .map(|(from, to)| Operation::Rename {
                from: from.clone(),
                to: to.clone(),
            })
            .collect();
        let mut updates = Vec::new();
        for thing in self.after.after_what_they_refer_to() {
            let Some(old) = before.at(&thing.address) else {
                operations.push(Operation::Create(thing.into()));
                continue;
            };
            let changes = self.fields.changes_between(old, thing);
            if !changes.is_empty() {
                updates.push(Operation::Update {
                    address: thing.address.clone(),
                    changes,
                });
            }
        }
        operations.extend(updates);
        let deleted = before
            .after_what_refers_to_them()
            .into_iter()
            .filter(|thing| self.after(&thing.address).is_none())
            .map(|thing| Operation::Delete(ThingOfAMigration::from(thing)));
        operations.extend(deleted);
        operations
    }
}
