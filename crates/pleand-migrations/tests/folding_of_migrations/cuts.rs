#![cfg(test)]

use std::collections::BTreeMap;

use pleand_migrations::{
    FieldOfAPlan, MigrationOfTheRecords, Operation, OperationOfAPlan, Origin, Past,
    RecordsOfAnEnvironment, StepOfAPlan, ThingOfTheRecords,
};
use pleand_state::Address;

type Fields = BTreeMap<String, FieldOfAPlan>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    address: Address,
    after: String,
    fields: Option<Fields>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Environment {
    service: BTreeMap<Origin, Fields>,
    rows: BTreeMap<Origin, Row>,
    migrations: Vec<MigrationOfTheRecords>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum End {
    Cut,
    Well,
}

fn things_in(fields: &Fields) -> impl Iterator<Item = &Origin> {
    fields.values().filter_map(|field| match field {
        FieldOfAPlan::Thing(origin) => Some(origin),
        FieldOfAPlan::Text(_)
        | FieldOfAPlan::Int(_)
        | FieldOfAPlan::Bool(_)
        | FieldOfAPlan::Secret(_) => None,
    })
}

impl Environment {
    pub fn records(&self) -> RecordsOfAnEnvironment {
        RecordsOfAnEnvironment {
            migrations: self.migrations.clone(),
            things: self
                .rows
                .iter()
                .map(|(origin, row)| ThingOfTheRecords {
                    origin: origin.clone(),
                    address: row.address.clone(),
                    after: row.after.clone(),
                    is_there: row.fields.is_some(),
                })
                .collect(),
        }
    }

    pub fn steps_in(&self, past: &Past) -> Vec<StepOfAPlan> {
        let standing = match past.standing_of(&self.records()) {
            Ok(standing) => standing,
            Err(fault) => panic!("{self:?} gave {fault}"),
        };
        past.plan_from(&standing).steps
    }

    pub fn run(&mut self, past: &Past, mut left: usize) -> End {
        for step in self.steps_in(past) {
            let last = step.migrations.last().unwrap().clone();
            assert!(self.rows.values().all(|row| row.after <= last), "{self:?}");
            self.begin(past, &step);
            for planned in &step.into_operations_by_thing() {
                if planned.operation.is_sent() {
                    if left == 0 {
                        return End::Cut;
                    }
                    left -= 1;
                    self.send(planned);
                }
                self.write(planned, &last);
                self.assert_that_it_is_sound();
            }
            for migration in &mut self.migrations {
                migration.is_carried_out = true;
            }
        }
        End::Well
    }

    pub fn carry_out_only(&mut self, past: &Past, places: &[usize]) {
        let step = self.steps_in(past).remove(0);
        self.begin(past, &step);
        for place in places {
            let planned = &step.operations[*place];
            self.send(planned);
            self.write(planned, step.migrations.last().unwrap());
        }
    }

    fn begin(&mut self, past: &Past, step: &StepOfAPlan) {
        for name in &step.migrations {
            if self.migrations.iter().all(|held| held.name != *name) {
                let (_, hash) = past.place_and_hash_of(name).unwrap();
                self.migrations.push(MigrationOfTheRecords {
                    name: name.clone(),
                    hash: hash.to_owned(),
                    is_carried_out: false,
                });
            }
        }
    }

    fn send(&mut self, planned: &OperationOfAPlan) {
        let fields: Fields = planned.fields.iter().cloned().collect();
        match &planned.operation {
            Operation::Create(_) => {
                let before = self.service.insert(planned.thing.clone(), fields);
                assert_eq!(before, None, "{planned:?} is made twice");
            }
            Operation::Update { changes, .. } => {
                let held = self.service.get_mut(&planned.thing).unwrap();
                for change in changes.iter().filter(|change| change.after.is_some()) {
                    let value = fields[&change.field].clone();
                    held.insert(change.field.clone(), value);
                }
            }
            Operation::Delete(_) => {
                assert!(self.service.remove(&planned.thing).is_some(), "{planned:?}");
            }
            Operation::Rename { .. } => panic!("{planned:?} is sent"),
        }
    }

    fn write(&mut self, planned: &OperationOfAPlan, after: &str) {
        let managed: Fields = planned.fields.iter().cloned().collect();
        let before = self
            .rows
            .get(&planned.thing)
            .and_then(|row| row.fields.clone());
        let fields = match &planned.operation {
            Operation::Create(_) => {
                assert_eq!(before, None, "{planned:?}");
                Some(managed)
            }
            Operation::Update { changes, .. } => {
                let mut changed = before.unwrap();
                for change in changes {
                    let held = changed.remove(&change.field);
                    assert_eq!(held.is_some(), change.before.is_some(), "{planned:?}");
                    if change.after.is_some() {
                        assert_ne!(held.as_ref(), Some(&managed[&change.field]));
                        changed.insert(change.field.clone(), managed[&change.field].clone());
                    }
                }
                assert_eq!(changed, managed, "{planned:?}");
                Some(managed)
            }
            Operation::Rename { .. } => {
                assert_eq!(before, Some(managed), "{planned:?}");
                before
            }
            Operation::Delete(_) => {
                assert_eq!(before, Some(managed), "{planned:?}");
                None
            }
        };
        let row = Row {
            address: planned.address.clone(),
            after: after.to_owned(),
            fields,
        };
        self.rows.insert(planned.thing.clone(), row);
    }

    fn assert_that_it_is_sound(&self) {
        let there = || {
            self.rows
                .iter()
                .filter_map(|(origin, row)| Some((origin, row.fields.as_ref()?)))
        };
        assert!(there().map(|(origin, _)| origin).eq(self.service.keys()));
        for (origin, _) in there() {
            let mut above = Some(origin);
            for _ in 0..=self.service.len() {
                above = above
                    .and_then(|other| things_in(self.rows[other].fields.as_ref().unwrap()).next());
            }
            assert_eq!(above, None, "{self:?}");
        }
    }

    pub fn shown(&self) -> Vec<String> {
        let mut shown: Vec<String> = self
            .rows
            .iter()
            .filter_map(|(origin, row)| {
                let fields = row.fields.as_ref()?;
                let held = &self.service[origin];
                Some(format!("{origin:?} {:?} {fields:?} {held:?}", row.address))
            })
            .collect();
        shown.push(format!("{:?}", self.migrations));
        shown
    }
}
