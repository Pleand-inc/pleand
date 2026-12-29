use std::collections::{HashMap, HashSet};

use pleand_state::{Address, FieldOfAThing};

use crate::lives::{Life, Lives, Value};
use crate::operation::{Change, Operation, ThingOfAMigration};
use crate::order::each_after_what_goes_first;
use crate::starts::Starts;
use crate::timeline::Step;

pub(crate) struct Folding {
    pub(crate) starts: Starts,
    pub(crate) end: usize,
}

pub(crate) struct Folded {
    pub(crate) id: usize,
    pub(crate) operation: Operation,
}

impl Life {
    fn is_there_at(&self, moment: usize) -> bool {
        self.addresses.at(moment).is_some()
    }

    pub(crate) fn address_in(&self, step: Step) -> Option<&Address> {
        let at_the_end = self.addresses.at(step.end);
        at_the_end.or_else(|| self.addresses.at(step.start))
    }

    pub(crate) fn values_in(&self, step: Step) -> impl Iterator<Item = (&String, &Value)> {
        let moment = if self.is_there_at(step.end) {
            step.end
        } else {
            step.start
        };
        self.fields
            .iter()
            .filter_map(move |(name, values)| Some((name, values.at(moment)?)))
    }

    fn references_at(&self, moment: usize) -> impl Iterator<Item = usize> + '_ {
        self.fields
            .iter()
            .filter_map(move |(_, values)| match values.at(moment) {
                Some(Value::Thing(id)) => Some(*id),
                Some(Value::Text(_) | Value::Int(_) | Value::Bool(_) | Value::Secret(_)) | None => {
                    None
                }
            })
    }
}

fn in_this_order(ids: &[usize], goes_first: &[Vec<usize>]) -> Vec<usize> {
    each_after_what_goes_first(goes_first)
        .into_iter()
        .filter_map(|place| ids.get(place).copied())
        .collect()
}

impl Folding {
    pub(crate) fn step_of(&self, id: usize) -> Step {
        Step {
            start: self.starts.of(id),
            end: self.end,
        }
    }

    pub(crate) fn operations(&self, lives: &Lives) -> Vec<Folded> {
        let named = self.named(lives);
        let mut operations = self.renames(lives, &named);
        let mut updates = Vec::new();
        for id in self.after_what_they_refer_to(lives, &named) {
            if lives.is_there(id, self.step_of(id).start) {
                updates.extend(self.update(lives, id));
            } else {
                operations.extend(self.creation(lives, id));
            }
        }
        operations.extend(updates);
        operations.extend(self.deletions(lives, &named));
        operations
    }

    pub(crate) fn operation_on(&self, lives: &Lives, id: usize) -> Option<Folded> {
        let Step { start, end } = self.step_of(id);
        match (lives.is_there(id, start), lives.is_there(id, end)) {
            (false, true) => self.creation(lives, id),
            (true, true) => self.update(lives, id),
            (true, false) => self.deletion(lives, id),
            (false, false) => None,
        }
    }

    fn named(&self, lives: &Lives) -> Vec<usize> {
        let mut seen = HashSet::new();
        (self.starts.common()..self.end)
            .flat_map(|moment| lives.named_by_the_migration_before(moment + 1))
            .copied()
            .filter(|id| seen.insert(*id))
            .collect()
    }

    fn renames(&self, lives: &Lives, named: &[usize]) -> Vec<Folded> {
        let mut renames: Vec<(&Address, &Address, usize)> = named
            .iter()
            .filter_map(|id| {
                let addresses = &lives.life(*id)?.addresses;
                let step = self.step_of(*id);
                Some((addresses.at(step.start)?, addresses.at(step.end)?, *id))
            })
            .filter(|(from, to, _)| from != to)
            .collect();
        renames.sort();
        renames
            .into_iter()
            .map(|(from, to, id)| Folded {
                id,
                operation: Operation::Rename {
                    from: from.clone(),
                    to: to.clone(),
                },
            })
            .collect()
    }

    fn after_what_they_refer_to(&self, lives: &Lives, named: &[usize]) -> Vec<usize> {
        let mut ids: Vec<usize> = named
            .iter()
            .copied()
            .filter(|id| lives.is_there(*id, self.end))
            .collect();
        let mut places: HashMap<usize, usize> = ids
            .iter()
            .enumerate()
            .map(|(place, id)| (*id, place))
            .collect();
        let mut goes_first = Vec::new();
        while let Some(life) = ids.get(goes_first.len()).and_then(|id| lives.life(*id)) {
            let references = life.references_at(self.end).map(|id| {
                *places.entry(id).or_insert_with(|| {
                    ids.push(id);
                    ids.len() - 1
                })
            });
            goes_first.push(references.collect());
        }
        in_this_order(&ids, &goes_first)
    }

    fn deletions(&self, lives: &Lives, named: &[usize]) -> Vec<Folded> {
        let deleted: Vec<usize> = named
            .iter()
            .copied()
            .filter(|id| {
                lives.is_there(*id, self.step_of(*id).start) && !lives.is_there(*id, self.end)
            })
            .collect();
        let places: HashMap<usize, usize> = deleted
            .iter()
            .enumerate()
            .map(|(place, id)| (*id, place))
            .collect();
        let mut referring = vec![Vec::new(); deleted.len()];
        for (place, id) in deleted.iter().enumerate() {
            let start = self.step_of(*id).start;
            let references = lives
                .life(*id)
                .into_iter()
                .flat_map(|life| life.references_at(start));
            for reference in references.filter_map(|id| places.get(&id)) {
                if let Some(referring) = referring.get_mut(*reference) {
                    referring.push(place);
                }
            }
        }
        in_this_order(&deleted, &referring)
            .into_iter()
            .filter_map(|id| self.deletion(lives, id))
            .collect()
    }

    fn given(&self, lives: &Lives, value: &Value) -> Option<FieldOfAThing> {
        value.given(|id| lives.life(id)?.address_in(self.step_of(id)).cloned())
    }

    fn thing(&self, lives: &Lives, id: usize) -> Option<ThingOfAMigration> {
        let life = lives.life(id)?;
        let step = self.step_of(id);
        Some(ThingOfAMigration {
            address: life.address_in(step)?.clone(),
            ty: life.ty.clone(),
            fields: life
                .values_in(step)
                .filter_map(|(name, value)| Some((name.clone(), self.given(lives, value)?)))
                .collect(),
        })
    }

    fn creation(&self, lives: &Lives, id: usize) -> Option<Folded> {
        let operation = self.thing(lives, id).map(Operation::Create)?;
        Some(Folded { id, operation })
    }

    fn deletion(&self, lives: &Lives, id: usize) -> Option<Folded> {
        let operation = self.thing(lives, id).map(Operation::Delete)?;
        Some(Folded { id, operation })
    }

    fn update(&self, lives: &Lives, id: usize) -> Option<Folded> {
        let life = lives.life(id)?;
        let step = self.step_of(id);
        let changes: Vec<Change> = life
            .fields
            .iter()
            .map(|(name, values)| (name, values.at(step.start), values.at(step.end)))
            .filter(|(_, before, after)| before != after)
            .map(|(name, before, after)| Change {
                field: name.clone(),
                before: before.and_then(|value| self.given(lives, value)),
                after: after.and_then(|value| self.given(lives, value)),
            })
            .collect();
        let address = life.address_in(step)?.clone();
        (!changes.is_empty()).then_some(Folded {
            id,
            operation: Operation::Update { address, changes },
        })
    }
}
