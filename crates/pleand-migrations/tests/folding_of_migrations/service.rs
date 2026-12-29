#![cfg(test)]

use std::collections::BTreeMap;

use pleand_migrations::{Operation, ThingOfAMigration};
use pleand_state::{Address, FieldOfAThing, Thing};

type Fields = BTreeMap<String, FieldOfAThing>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kept {
    Value(FieldOfAThing),
    Thing(usize),
}

#[derive(Debug, Clone, Default)]
struct Managed {
    number: usize,
    fields: Fields,
}

#[derive(Debug, Clone, Default)]
pub struct Service {
    managed: BTreeMap<Address, Managed>,
    kept: BTreeMap<usize, BTreeMap<String, Kept>>,
    count_at_the_start: usize,
    next_number: usize,
}

fn reference(field: &FieldOfAThing) -> Option<&Address> {
    match field {
        FieldOfAThing::Reference(address) => Some(address),
        FieldOfAThing::Text(_)
        | FieldOfAThing::Int(_)
        | FieldOfAThing::Bool(_)
        | FieldOfAThing::Secret(_) => None,
    }
}

impl Service {
    pub fn with(things: &[Thing]) -> Self {
        let mut service = Self::default();
        for (number, thing) in things.iter().enumerate() {
            let managed = Managed {
                number,
                fields: Fields::new(),
            };
            service.managed.insert(thing.address.clone(), managed);
            service.kept.insert(number, BTreeMap::new());
        }
        service.count_at_the_start = things.len();
        service.next_number = things.len();
        for thing in things {
            for (name, value) in &thing.fields {
                service.write(&thing.address, (name, Some(value)));
            }
        }
        service
    }

    fn write(&mut self, address: &Address, (name, value): (&str, Option<&FieldOfAThing>)) {
        let kept = value.map(|value| match reference(value) {
            Some(other) => Kept::Thing(self.managed[other].number),
            None => Kept::Value(value.clone()),
        });
        let managed = self.managed.get_mut(address).unwrap();
        managed.fields.remove(name);
        if let (Some(value), Some(kept)) = (value, kept) {
            managed.fields.insert(name.to_owned(), value.clone());
            let of_the_service = self.kept.get_mut(&managed.number).unwrap();
            of_the_service.insert(name.to_owned(), kept);
        }
    }

    pub fn carry_out(&mut self, step: &[Operation]) {
        let renames: BTreeMap<&Address, &Address> = step
            .iter()
            .map_while(|operation| match operation {
                Operation::Rename { from, to } => Some((from, to)),
                Operation::Create(_) | Operation::Update { .. } | Operation::Delete(_) => None,
            })
            .collect();
        let (renaming, others) = step.split_at(renames.len());
        assert!(!renaming.iter().any(Operation::is_sent));
        self.rename(&renames);
        self.assert_that_it_is_sound();
        for operation in others {
            let before = self.kept.clone();
            self.carry_out_one(operation);
            assert!(operation.is_sent() || self.kept == before, "{operation}");
            self.assert_that_it_is_sound();
        }
    }

    fn rename(&mut self, renames: &BTreeMap<&Address, &Address>) {
        let after = |address: &Address| (*renames.get(address).unwrap_or(&address)).clone();
        let count = self.managed.len();
        assert!(renames.keys().all(|from| self.managed.contains_key(from)));
        self.managed = std::mem::take(&mut self.managed)
            .into_iter()
            .map(|(address, mut managed)| {
                for field in managed.fields.values_mut() {
                    if let Some(other) = reference(field) {
                        *field = FieldOfAThing::Reference(after(other));
                    }
                }
                (after(&address), managed)
            })
            .collect();
        assert_eq!(self.managed.len(), count);
    }

    fn carry_out_one(&mut self, operation: &Operation) {
        match operation {
            Operation::Rename { from, to } => panic!("{from} => {to} is not among the first"),
            Operation::Create(thing) => self.create(thing),
            Operation::Update { address, changes } => {
                for change in changes {
                    let held = self.managed[address].fields.get(&change.field);
                    assert_eq!(held, change.before.as_ref());
                    self.write(address, (&change.field, change.after.as_ref()));
                }
            }
            Operation::Delete(thing) => {
                let managed = self.managed.remove(&thing.address).unwrap();
                assert_eq!(managed.fields, thing.fields.iter().cloned().collect());
                self.kept.remove(&managed.number).unwrap();
            }
        }
    }

    fn create(&mut self, thing: &ThingOfAMigration) {
        let managed = Managed {
            number: self.next_number,
            fields: Fields::new(),
        };
        self.kept.insert(self.next_number, BTreeMap::new());
        self.next_number += 1;
        let before = self.managed.insert(thing.address.clone(), managed);
        assert!(before.is_none());
        for (name, value) in &thing.fields {
            self.write(&thing.address, (name, Some(value)));
        }
    }

    fn assert_that_it_is_sound(&self) {
        for managed in self.managed.values() {
            let mut above = managed.fields.values().find_map(reference);
            for _ in &self.managed {
                above =
                    above.and_then(|other| self.managed[other].fields.values().find_map(reference));
            }
            assert_eq!(above, None, "{self:?}");
        }
    }

    fn number_at_the_start(&self, number: usize) -> Option<usize> {
        (number < self.count_at_the_start).then_some(number)
    }

    fn shown_value(&self, kept: &Kept) -> String {
        let Kept::Thing(number) = kept else {
            return format!("{kept:?}");
        };
        let mut things = self.managed.iter();
        let place = things.find(|(_, managed)| managed.number == *number);
        format!(
            "{:?} at {:?}",
            self.number_at_the_start(*number),
            place.map(|(address, _)| address)
        )
    }

    pub fn shown(&self) -> Vec<String> {
        assert_eq!(self.managed.len(), self.kept.len());
        self.managed
            .iter()
            .map(|(address, managed)| {
                let kept: Vec<(&String, String)> = self.kept[&managed.number]
                    .iter()
                    .map(|(name, value)| (name, self.shown_value(value)))
                    .collect();
                let number = self.number_at_the_start(managed.number);
                format!("{address} {number:?} {:?} {kept:?}", managed.fields)
            })
            .collect()
    }
}
