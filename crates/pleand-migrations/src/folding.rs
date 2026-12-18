use std::collections::{HashMap, HashSet};

use pleand_state::{Address, FieldOfAThing};

use crate::lives::{Life, Lives, Value};
use crate::operation::{Change, Operation, ThingOfAMigration};
use crate::order::each_after_what_goes_first;
use crate::timeline::Step;

impl Life {
    fn is_there_at(&self, moment: usize) -> bool {
        self.addresses.at(moment).is_some()
    }

    fn address_in(&self, step: Step) -> Option<&Address> {
        let at_the_end = self.addresses.at(step.end);
        at_the_end.or_else(|| self.addresses.at(step.start))
    }

    fn references_at(&self, moment: usize) -> impl Iterator<Item = usize> + '_ {
        self.fields
            .iter()
            .filter_map(move |(_, values)| match values.at(moment) {
                Some(Value::Thing(id)) => Some(*id),
                Some(Value::OfItsOwn(_)) | None => None,
            })
    }
}

fn in_this_order(ids: &[usize], goes_first: &[Vec<usize>]) -> Vec<usize> {
    each_after_what_goes_first(goes_first)
        .into_iter()
        .filter_map(|place| ids.get(place).copied())
        .collect()
}

impl Lives {
    pub(crate) fn operations_in(&self, step: Step) -> Vec<Operation> {
        let named = self.named_in(step);
        let mut operations = self.renames_in(step, &named);
        let mut updates = Vec::new();
        for id in self.after_what_they_refer_to(&named, step.end) {
            if self.is_there(id, step.start) {
                updates.extend(self.update_in(step, id));
            } else {
                operations.extend(self.thing_in(step, id).map(Operation::Create));
            }
        }
        operations.extend(updates);
        operations.extend(self.deletions_in(step, &named));
        operations
    }

    fn named_in(&self, step: Step) -> Vec<usize> {
        let mut seen = HashSet::new();
        (step.start..step.end)
            .flat_map(|moment| self.named_by_the_migration_before(moment + 1))
            .copied()
            .filter(|id| seen.insert(*id))
            .collect()
    }

    fn is_there(&self, id: usize, moment: usize) -> bool {
        self.life(id).is_some_and(|life| life.is_there_at(moment))
    }

    fn renames_in(&self, step: Step, named: &[usize]) -> Vec<Operation> {
        let mut renames: Vec<(&Address, &Address)> = named
            .iter()
            .filter_map(|id| {
                let addresses = &self.life(*id)?.addresses;
                Some((addresses.at(step.start)?, addresses.at(step.end)?))
            })
            .filter(|(from, to)| from != to)
            .collect();
        renames.sort();
        renames
            .into_iter()
            .map(|(from, to)| Operation::Rename {
                from: from.clone(),
                to: to.clone(),
            })
            .collect()
    }

    fn after_what_they_refer_to(&self, named: &[usize], moment: usize) -> Vec<usize> {
        let mut ids: Vec<usize> = named
            .iter()
            .copied()
            .filter(|id| self.is_there(*id, moment))
            .collect();
        let mut places: HashMap<usize, usize> = ids
            .iter()
            .enumerate()
            .map(|(place, id)| (*id, place))
            .collect();
        let mut goes_first = Vec::new();
        while let Some(life) = ids.get(goes_first.len()).and_then(|id| self.life(*id)) {
            let references = life.references_at(moment).map(|id| {
                *places.entry(id).or_insert_with(|| {
                    ids.push(id);
                    ids.len() - 1
                })
            });
            goes_first.push(references.collect());
        }
        in_this_order(&ids, &goes_first)
    }

    fn deletions_in(&self, step: Step, named: &[usize]) -> Vec<Operation> {
        let deleted: Vec<usize> = named
            .iter()
            .copied()
            .filter(|id| self.is_there(*id, step.start) && !self.is_there(*id, step.end))
            .collect();
        let places: HashMap<usize, usize> = deleted
            .iter()
            .enumerate()
            .map(|(place, id)| (*id, place))
            .collect();
        let mut referring = vec![Vec::new(); deleted.len()];
        for (place, id) in deleted.iter().enumerate() {
            let references = self
                .life(*id)
                .into_iter()
                .flat_map(|life| life.references_at(step.start));
            for reference in references.filter_map(|id| places.get(&id)) {
                if let Some(referring) = referring.get_mut(*reference) {
                    referring.push(place);
                }
            }
        }
        in_this_order(&deleted, &referring)
            .into_iter()
            .filter_map(|id| self.thing_in(step, id).map(Operation::Delete))
            .collect()
    }

    fn given_in(&self, step: Step, value: &Value) -> Option<FieldOfAThing> {
        match value {
            Value::OfItsOwn(value) => Some(value.clone()),
            Value::Thing(id) => {
                let address = self.life(*id)?.address_in(step)?;
                Some(FieldOfAThing::Reference(address.clone()))
            }
        }
    }

    fn thing_in(&self, step: Step, id: usize) -> Option<ThingOfAMigration> {
        let life = self.life(id)?;
        let moment = if life.is_there_at(step.end) {
            step.end
        } else {
            step.start
        };
        Some(ThingOfAMigration {
            address: life.address_in(step)?.clone(),
            ty: life.ty.clone(),
            fields: life
                .fields
                .iter()
                .filter_map(|(name, values)| {
                    let value = self.given_in(step, values.at(moment)?)?;
                    Some((name.clone(), value))
                })
                .collect(),
        })
    }

    fn update_in(&self, step: Step, id: usize) -> Option<Operation> {
        let life = self.life(id)?;
        let changes: Vec<Change> = life
            .fields
            .iter()
            .map(|(name, values)| (name, values.at(step.start), values.at(step.end)))
            .filter(|(_, before, after)| before != after)
            .map(|(name, before, after)| Change {
                field: name.clone(),
                before: before.and_then(|value| self.given_in(step, value)),
                after: after.and_then(|value| self.given_in(step, value)),
            })
            .collect();
        (!changes.is_empty()).then_some(Operation::Update {
            address: life.address_in(step)?.clone(),
            changes,
        })
    }
}
