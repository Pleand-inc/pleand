use std::collections::BTreeMap;
use std::mem;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use pleand_migrations::{
    FieldOfAPlan, MigrationOfTheRecords, Operation, OperationOfAPlan, Origin, Past, Plan,
    RecordsDoNotFit, RecordsOfAnEnvironment, Standing, StepOfAPlan, ThingOfTheRecords,
};
use pleand_state::{Address, Environment};

use crate::carrying::ThingThatChanged;
use crate::failure::{Failure, RefusedRecords};
use crate::request::{Body, Kind, Request, Value};
use crate::rows::{
    Assigned, FieldInARow, FieldOfATarget, MigrationRow, RequestRow, TargetRow, ThingRow,
};
use crate::store::{HeldRecords, HeldRequest, HeldThing};
use crate::targets::{first_other_account, rows_of};

const NO_SUCH_REQUEST: &str = "no migration gives the request without an answer";

const NULL_CHARACTER: char = '\0';

pub(crate) struct Memory {
    environment: Environment,
    past: Past,
    named_targets: BTreeMap<String, TargetRow>,
    held_targets: Vec<TargetRow>,
    migrations: Vec<MigrationOfTheRecords>,
    things: BTreeMap<Origin, HeldThing>,
}

pub(crate) struct InFlight {
    pub(crate) origin: Origin,
    pub(crate) request: Request,
    pub(crate) row: ThingRow,
    pub(crate) since: SystemTime,
}

fn moment_of(microseconds: i64) -> SystemTime {
    UNIX_EPOCH + Duration::from_micros(u64::try_from(microseconds).unwrap_or(0))
}

impl InFlight {
    pub(crate) fn note(&self) -> RequestRow {
        RequestRow {
            made_in: self.row.made_in.clone(),
            made_at: self.row.made_at.clone(),
            address: self.row.address.clone(),
            kind: self.request.kind().to_string(),
            after: self.row.after.clone(),
        }
    }
}

fn is_kept(text: &str) -> bool {
    !text.contains(NULL_CHARACTER)
}

impl Memory {
    pub(crate) fn of(environment: Environment, past: Past, held: Option<&mut HeldRecords>) -> Self {
        let mut memory = Self {
            named_targets: rows_of(&environment),
            environment,
            past,
            held_targets: Vec::new(),
            migrations: Vec::new(),
            things: BTreeMap::new(),
        };
        if let Some(held) = held {
            memory.held_targets = mem::take(&mut held.targets);
            memory.migrations = mem::take(&mut held.migrations);
            memory.things = mem::take(&mut held.things)
                .into_iter()
                .map(|thing| (thing.origin.clone(), thing))
                .collect();
        }
        memory
    }

    pub(crate) fn name_of_the_environment(&self) -> &str {
        &self.environment.name
    }

    pub(crate) fn standing(&self) -> Result<Standing, RecordsDoNotFit> {
        let things = self.things.values().map(|thing| ThingOfTheRecords {
            origin: thing.origin.clone(),
            address: thing.address.clone(),
            after: thing.after.clone(),
            is_there: thing.is_there,
        });
        self.past.standing_of(&RecordsOfAnEnvironment {
            migrations: self.migrations.clone(),
            things: things.collect(),
        })
    }

    pub(crate) fn plan_from(&self, standing: &Standing) -> Plan {
        self.past.plan_from(standing)
    }

    pub(crate) fn keeps_the_accounts(&self) -> Result<(), RefusedRecords> {
        match first_other_account(&self.held_targets, &self.named_targets) {
            Some(refused) => Err(refused),
            None => Ok(()),
        }
    }

    pub(crate) fn can_carry_out(&self, plan: &Plan) -> Result<(), RefusedRecords> {
        for target in self.named_targets.values() {
            let with_a_null = target.fields.iter().find(|(_, field)| match field {
                FieldOfATarget::Int(_) => false,
                FieldOfATarget::Text(text) | FieldOfATarget::Secret { secret: text } => {
                    !is_kept(text)
                }
            });
            if let Some((field, _)) = with_a_null {
                return Err(RefusedRecords::NullCharacter {
                    place: target.name.clone(),
                    field: field.clone(),
                });
            }
        }
        plan.steps
            .iter()
            .flat_map(|step| &step.operations)
            .try_for_each(|planned| self.can_be_carried_out(planned))
    }

    fn can_be_carried_out(&self, planned: &OperationOfAPlan) -> Result<(), RefusedRecords> {
        self.target_of(&planned.address)?;
        let with_a_null = planned.fields.iter().find(|(_, field)| match field {
            FieldOfAPlan::Int(_) | FieldOfAPlan::Thing(_) => false,
            FieldOfAPlan::Text(text) | FieldOfAPlan::Secret(text) => !is_kept(text),
        });
        match with_a_null {
            Some((field, _)) => Err(RefusedRecords::NullCharacter {
                place: planned.address.to_string(),
                field: field.clone(),
            }),
            None => Ok(()),
        }
    }

    fn target_of(&self, address: &Address) -> Result<&TargetRow, RefusedRecords> {
        self.named_targets
            .get(&address.target)
            .ok_or_else(|| RefusedRecords::WithoutATarget {
                environment: self.environment.name.clone(),
                target: address.target.clone(),
            })
    }

    pub(crate) fn targets_with_another_secret(&self) -> BTreeMap<String, TargetRow> {
        self.held_targets
            .iter()
            .filter_map(|held| {
                let named = self.named_targets.get(&held.name)?;
                (named != held).then(|| (named.name.clone(), named.clone()))
            })
            .collect()
    }

    pub(crate) fn targets_of(&self, step: &StepOfAPlan) -> BTreeMap<String, TargetRow> {
        step.operations
            .iter()
            .filter_map(|planned| self.named_targets.get(&planned.address.target))
            .map(|target| (target.name.clone(), target.clone()))
            .collect()
    }

    pub(crate) fn rows_of_the_migrations(
        &self,
        step: &StepOfAPlan,
    ) -> BTreeMap<usize, MigrationRow> {
        step.migrations
            .iter()
            .filter_map(|name| {
                let (place, hash) = self.past.place_and_hash_of(name)?;
                let row = MigrationRow {
                    name: name.clone(),
                    place,
                    hash: hash.to_owned(),
                    is_carried_out: false,
                };
                Some((place, row))
            })
            .collect()
    }

    pub(crate) fn take(&mut self, changed: &ThingThatChanged) {
        let ThingThatChanged { origin, row } = changed;
        let thing = HeldThing {
            origin: origin.clone(),
            address: row.address.clone(),
            after: row.after.clone(),
            is_there: row.is_there,
            assigned: row.assigned.clone(),
        };
        self.things.insert(origin.clone(), thing);
    }

    fn assigned_to(&self, origin: &Origin) -> Result<&Assigned, RefusedRecords> {
        self.things
            .get(origin)
            .map(|thing| &thing.assigned)
            .ok_or_else(|| RefusedRecords::not_read(&origin.address, &"it is not there"))
    }

    fn value_of(&self, field: &FieldOfAPlan) -> Result<Value, RefusedRecords> {
        Ok(match field {
            FieldOfAPlan::Text(text) => Value::Text(text.clone()),
            FieldOfAPlan::Int(number) => Value::Int(*number),
            FieldOfAPlan::Secret(name) => Value::Secret(name.clone()),
            FieldOfAPlan::Thing(origin) => Value::Thing(self.assigned_to(origin)?.clone()),
        })
    }

    fn values_of(
        &self,
        fields: &[(String, FieldOfAPlan)],
    ) -> Result<Vec<(String, Value)>, RefusedRecords> {
        fields
            .iter()
            .map(|(name, field)| Ok((name.clone(), self.value_of(field)?)))
            .collect()
    }

    pub(crate) fn row_of(
        &self,
        planned: &OperationOfAPlan,
        after: &str,
    ) -> Result<ThingRow, RefusedRecords> {
        let target = self.target_of(&planned.address)?;
        let (is_there, assigned) = match planned.operation {
            Operation::Create(_) => (true, Assigned::default()),
            Operation::Rename { .. } | Operation::Update { .. } => {
                (true, self.assigned_to(&planned.thing)?.clone())
            }
            Operation::Delete(_) => (false, self.assigned_to(&planned.thing)?.clone()),
        };
        let fields = self.values_of(&planned.fields)?;
        Ok(ThingRow {
            made_in: planned.thing.migration.clone(),
            made_at: planned.thing.address.clone(),
            address: planned.address.clone(),
            provider: target.provider.clone(),
            ty: planned.ty.clone(),
            fields: fields
                .into_iter()
                .map(|(name, value)| (name, FieldInARow::from(value)))
                .collect(),
            assigned,
            after: after.to_owned(),
            is_there,
        })
    }

    pub(crate) fn sent(
        &self,
        planned: &OperationOfAPlan,
        after: &str,
    ) -> Result<InFlight, RefusedRecords> {
        let row = self.row_of(planned, after)?;
        let thing = row.assigned.clone();
        let fields = self.values_of(&planned.fields)?;
        let body = match &planned.operation {
            Operation::Create(_) => Body::Create { fields },
            Operation::Delete(_) => Body::Delete { thing },
            Operation::Rename { .. } => Body::Update {
                thing,
                fields: Vec::new(),
            },
            Operation::Update { changes, .. } => Body::Update {
                thing,
                fields: fields
                    .into_iter()
                    .filter(|(name, _)| changes.iter().any(|change| change.field == *name))
                    .collect(),
            },
        };
        Ok(InFlight {
            origin: planned.thing.clone(),
            request: Request {
                address: planned.address.clone(),
                ty: planned.ty.clone(),
                body,
            },
            row,
            since: SystemTime::now(),
        })
    }

    pub(crate) fn in_flight(&self, held: &HeldRequest) -> Result<InFlight, Failure> {
        let planned = self
            .past
            .operation_on(&self.standing()?, (&held.origin, &held.after))
            .filter(|planned| Kind::of(&planned.operation) == Some(held.kind))
            .ok_or_else(|| RefusedRecords::not_read(&held.address, &NO_SUCH_REQUEST))?;
        Ok(InFlight {
            since: moment_of(held.written_at),
            ..self.sent(&planned, &held.after)?
        })
    }
}
