use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::mem;
use std::num::NonZeroUsize;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use pleand_migrations::{
    FieldOfAPlan, MigrationOfTheRecords, OperationOfAPlan, Origin, Past, Plan, RecordsDoNotFit,
    RecordsOfAnEnvironment, Standing, StateOfAThing, StepOfAPlan, ThingOfTheRecords,
};
use pleand_state::{Address, Environment, OnDrift};

use crate::clock::Clock;
use crate::comparison::{FieldToCompare, Group, ManagedThing};
use crate::failure::{Failure, RefusedRecords};
use crate::reading::{Found, ThingRead, ThingToRead};
use crate::request::{Body, Kind, Request, Value};
use crate::rows::{
    is_kept, Assigned, FieldInARow, FieldOfATarget, MigrationRow, RequestRow, TargetRow, ThingRow,
};
use crate::store::{HeldRecords, HeldRequest, HeldThing};
use crate::targets::{first_other_account, rows_of};
use crate::there::{FieldThatWasThere, WhatWasThere};
use crate::work::{Deed, Step, Work};

const NO_SUCH_REQUEST: &str = "no migration gives the request without an answer";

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
    pub(crate) there: WhatWasThere,
    pub(crate) read_at: Option<Clock>,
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
            there: self.there.clone(),
        }
    }
}

fn field_in(fields: &[(String, FieldOfAPlan)], name: &str) -> Option<FieldOfAPlan> {
    let (_, field) = fields.iter().find(|(field, _)| field == name)?;
    Some(field.clone())
}

fn is_a_secret(field: &FieldOfAPlan) -> bool {
    match field {
        FieldOfAPlan::Secret(_) => true,
        FieldOfAPlan::Text(_)
        | FieldOfAPlan::Int(_)
        | FieldOfAPlan::Bool(_)
        | FieldOfAPlan::Thing(_) => false,
    }
}

fn manages_each(state: &StateOfAThing, names: &BTreeSet<String>) -> bool {
    let mut names_in_it = names.iter().map(|name| field_in(&state.fields, name));
    !names.is_empty() && names_in_it.all(|field| field.is_some())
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
                FieldOfATarget::Int(_) | FieldOfATarget::Bool(_) => false,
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
            FieldOfAPlan::Int(_) | FieldOfAPlan::Bool(_) | FieldOfAPlan::Thing(_) => false,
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

    fn targets_of(&self, step: &StepOfAPlan) -> BTreeMap<String, TargetRow> {
        step.operations
            .iter()
            .filter_map(|planned| self.named_targets.get(&planned.address.target))
            .map(|target| (target.name.clone(), target.clone()))
            .collect()
    }

    pub(crate) fn step_of(&self, step: StepOfAPlan) -> Step {
        let after = step.migrations.last().cloned().unwrap_or_default();
        Step {
            migrations: self.rows_of_the_migrations(&step),
            targets: self.targets_of(&step),
            works: step
                .into_operations_by_thing()
                .into_iter()
                .map(|planned| Work::of(planned, &after))
                .collect(),
            has_begun: false,
        }
    }

    fn rows_of_the_migrations(&self, step: &StepOfAPlan) -> BTreeMap<usize, MigrationRow> {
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

    pub(crate) fn take(&mut self, origin: &Origin, row: &ThingRow) {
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
            FieldOfAPlan::Bool(value) => Value::Bool(*value),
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

    pub(crate) fn row_of(&self, work: &Work) -> Result<ThingRow, RefusedRecords> {
        let target = self.target_of(&work.state.address)?;
        let (is_there, assigned) = match work.deed {
            Deed::Create => (true, Assigned::default()),
            Deed::NoRequest | Deed::Update(_) => (true, self.assigned_to(&work.thing)?.clone()),
            Deed::Delete => (false, self.assigned_to(&work.thing)?.clone()),
        };
        let fields = self.values_of(&work.state.fields)?;
        Ok(ThingRow {
            made_in: work.thing.migration.clone(),
            made_at: work.thing.address.clone(),
            address: work.state.address.clone(),
            provider: target.provider.clone(),
            ty: work.state.ty.clone(),
            fields: fields
                .into_iter()
                .map(|(name, value)| (name, FieldInARow::from(value)))
                .collect(),
            assigned,
            after: work.after.clone(),
            is_there,
        })
    }

    fn body_of(&self, work: &Work) -> Result<Body, RefusedRecords> {
        let fields = self.values_of(&work.state.fields)?;
        Ok(match &work.deed {
            Deed::Create => Body::Create { fields },
            Deed::Delete => Body::Delete {
                thing: self.assigned_to(&work.thing)?.clone(),
            },
            Deed::NoRequest => Body::Update {
                thing: self.assigned_to(&work.thing)?.clone(),
                fields: Vec::new(),
            },
            Deed::Update(sent) => Body::Update {
                thing: self.assigned_to(&work.thing)?.clone(),
                fields: fields
                    .into_iter()
                    .filter(|(name, _)| sent.contains(name))
                    .collect(),
            },
        })
    }

    pub(crate) fn sent(
        &self,
        work: &Work,
        there: WhatWasThere,
    ) -> Result<InFlight, RefusedRecords> {
        Ok(InFlight {
            origin: work.thing.clone(),
            request: Request {
                address: work.state.address.clone(),
                ty: work.state.ty.clone(),
                body: self.body_of(work)?,
            },
            row: self.row_of(work)?,
            since: SystemTime::now(),
            there,
            read_at: None,
        })
    }

    fn work_of(&self, held: &HeldRequest) -> Result<Option<Work>, RecordsDoNotFit> {
        let deed = match held.kind {
            Kind::Create | Kind::Delete => {
                let planned = self
                    .past
                    .operation_on(&self.standing()?, (&held.origin, &held.after))
                    .filter(|planned| Kind::of(&planned.operation) == Some(held.kind));
                return Ok(planned.map(|planned| Work::of(planned, &held.after)));
            }
            Kind::Update => held.there.iter().map(|was| was.field.clone()).collect(),
        };
        let state = self.past.state_of(&held.origin, &held.after);
        Ok(state
            .filter(|state| manages_each(state, &deed))
            .map(|state| Work {
                thing: held.origin.clone(),
                after: held.after.clone(),
                state,
                deed: Deed::Update(deed),
            }))
    }

    pub(crate) fn in_flight(&self, held: &HeldRequest) -> Result<InFlight, Failure> {
        let work = self
            .work_of(held)?
            .ok_or_else(|| RefusedRecords::not_read(&held.address, &NO_SUCH_REQUEST))?;
        let there = WhatWasThere::Fields(held.there.clone());
        Ok(InFlight {
            since: moment_of(held.written_at),
            ..self.sent(&work, there)?
        })
    }

    pub(crate) fn on_drift(&self) -> OnDrift {
        self.environment.on_drift
    }

    fn as_last_written(&self, thing: &Origin) -> Vec<(String, FieldOfAPlan)> {
        let after = self.things.get(thing).map(|held| &held.after);
        let state = after.and_then(|after| self.past.state_of(thing, after));
        state.map_or_else(Vec::new, |state| state.fields)
    }

    fn in_the_end(&self, thing: &Origin) -> Option<StateOfAThing> {
        self.past.state_of(thing, self.past.name_of_the_last()?)
    }

    fn found_in(&self, field: &FieldOfAPlan) -> Option<Found> {
        Some(match field {
            FieldOfAPlan::Text(text) => Found::Text(text.clone()),
            FieldOfAPlan::Int(number) => Found::Int(*number),
            FieldOfAPlan::Bool(value) => Found::Bool(*value),
            FieldOfAPlan::Thing(origin) => Found::Thing(self.things.get(origin)?.assigned.clone()),
            FieldOfAPlan::Secret(_) => return None,
        })
    }

    pub(crate) fn managed(&self, thing: &Origin) -> ManagedThing {
        let Some(end) = self.in_the_end(thing) else {
            return ManagedThing::default();
        };
        let fields = self.as_last_written(thing).into_iter();
        let fields = fields.filter_map(|(name, written)| {
            let wanted = field_in(&end.fields, &name).filter(|field| !is_a_secret(field))?;
            Some(FieldToCompare {
                written: self.found_in(&written)?,
                wanted: self.found_in(&wanted),
                name,
            })
        });
        ManagedThing {
            fields: fields.collect(),
            is_there_in_the_end: true,
        }
    }

    pub(crate) fn to_read_for(&self, work: &Work) -> Option<ThingToRead> {
        let written = self.as_last_written(&work.thing);
        let is_readable = |name: &String| {
            let sides = [&written, &work.state.fields].map(|fields| field_in(fields, name));
            !sides.iter().flatten().any(is_a_secret)
        };
        let names: BTreeSet<String> = match &work.deed {
            Deed::NoRequest | Deed::Create => return None,
            Deed::Update(sent) => sent.clone(),
            Deed::Delete => written.iter().map(|(name, _)| name.clone()).collect(),
        };
        Some(ThingToRead {
            address: work.state.address.clone(),
            assigned: self.things.get(&work.thing)?.assigned.clone(),
            fields: names.into_iter().filter(is_readable).collect(),
            wants_the_whole: work.deed == Deed::Delete,
        })
    }

    pub(crate) fn groups_to_compare(
        &self,
        first_works: &BTreeMap<&Origin, &Work>,
        most: NonZeroUsize,
    ) -> VecDeque<Group> {
        let mut of_each_type: BTreeMap<(String, String), Vec<(Origin, ThingToRead)>> =
            BTreeMap::new();
        for (origin, held) in self.things.iter().filter(|(_, held)| held.is_there) {
            let Some(state) = self.past.state_of(origin, &held.after) else {
                continue;
            };
            let for_its_work = first_works
                .get(origin)
                .and_then(|work| self.to_read_for(work));
            let mut thing = for_its_work.unwrap_or_else(|| ThingToRead {
                address: held.address.clone(),
                assigned: held.assigned.clone(),
                fields: BTreeSet::new(),
                wants_the_whole: false,
            });
            let compared = self.managed(origin).fields.into_iter();
            thing.fields.extend(compared.map(|field| field.name));
            of_each_type
                .entry((held.address.target.clone(), state.ty))
                .or_default()
                .push((origin.clone(), thing));
        }
        of_each_type
            .into_iter()
            .flat_map(|(of, things)| {
                let groups: Vec<Group> = things
                    .chunks(most.get())
                    .map(|things| Group::of(&of, things.to_vec()))
                    .collect();
                groups
            })
            .collect()
    }

    pub(crate) fn what_was_there(&self, work: &Work, read: ThingRead) -> WhatWasThere {
        let written: BTreeMap<String, Option<Found>> = self
            .as_last_written(&work.thing)
            .into_iter()
            .map(|(name, field)| (name, self.found_in(&field)))
            .collect();
        let is_of_the_tool =
            |(name, found): (&String, &Found)| written.get(name) == Some(&Some(found.clone()));
        if let Some(whole) = read.whole {
            return WhatWasThere::whole(whole, read.fields.iter().all(is_of_the_tool));
        }
        let Deed::Update(sent) = &work.deed else {
            return WhatWasThere::nothing();
        };
        let fields = sent.iter().map(|name| match read.fields.get(name) {
            Some(found) => FieldThatWasThere {
                field: name.clone(),
                value: found.clone(),
                is_secret: false,
                is_of_the_tool: Some(is_of_the_tool((name, found))),
            },
            None => FieldThatWasThere::secret(name),
        });
        WhatWasThere::Fields(fields.collect())
    }

    pub(crate) fn write_back(&self, thing: &Origin, fields: BTreeSet<String>) -> Option<Work> {
        let after = self.things.get(thing)?.after.clone();
        Some(Work {
            thing: thing.clone(),
            state: self.past.state_of(thing, &after)?,
            after,
            deed: Deed::Update(fields),
        })
    }
}
