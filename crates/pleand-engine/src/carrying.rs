use std::collections::{BTreeMap, VecDeque};
use std::mem;
use std::time::Duration;

use pleand_migrations::{OperationOfAPlan, Origin, Plan, StepOfAPlan};

use crate::environment::Times;
use crate::failure::{Failure, LastRequest};
use crate::memory::{InFlight, Memory};
use crate::rows::{MigrationRow, TargetRow, ThingRow};
use crate::store::Store;
use crate::write::{NoteOfTheRequest, Write};

pub(crate) struct ThingThatChanged {
    pub(crate) origin: Origin,
    pub(crate) row: ThingRow,
}

struct StepUnderWay {
    last_migration: String,
    migrations: BTreeMap<usize, MigrationRow>,
    targets: BTreeMap<String, TargetRow>,
    operations: VecDeque<OperationOfAPlan>,
}

pub(crate) struct Carrying {
    store: Store,
    number: i64,
    times: Times,
    memory: Memory,
    steps: Option<VecDeque<StepUnderWay>>,
    targets_to_write: BTreeMap<String, TargetRow>,
}

impl StepUnderWay {
    fn of(step: StepOfAPlan, memory: &Memory) -> Self {
        Self {
            last_migration: step.migrations.last().cloned().unwrap_or_default(),
            migrations: memory.rows_of_the_migrations(&step),
            targets: memory.targets_of(&step),
            operations: step.into_operations_by_thing().into(),
        }
    }
}

fn under_way(plan: Plan, memory: &Memory) -> VecDeque<StepUnderWay> {
    let steps = plan.steps.into_iter();
    steps.map(|step| StepUnderWay::of(step, memory)).collect()
}

impl Carrying {
    pub(crate) fn begun((store, number): (Store, i64), times: Times, memory: Memory) -> Self {
        Self {
            store,
            number,
            times,
            targets_to_write: memory.targets_with_another_secret(),
            memory,
            steps: None,
        }
    }

    pub(crate) fn with_the_plan(self, plan: Plan) -> Self {
        Self {
            steps: Some(under_way(plan, &self.memory)),
            ..self
        }
    }

    pub(crate) fn times(&self) -> Times {
        self.times
    }

    pub(crate) fn time_until_the_request_is_over(&mut self) -> Result<Option<Duration>, Failure> {
        let age = self.store.age_of_the_request()?;
        let left = self.times.of_a_request().checked_sub(age);
        Ok(left.filter(|left| !left.is_zero()))
    }

    pub(crate) fn write(&mut self, write: Write, last: Option<LastRequest>) -> Result<(), Failure> {
        match self.store.write(self.number, write) {
            Ok(true) => Ok(()),
            Ok(false) => Err(Failure::AnotherRunTookOver),
            Err(reason) => Err(Failure::RecordsLost { reason, last }),
        }
    }

    fn put(&mut self, changed: ThingThatChanged, write: &mut Write) {
        self.memory.take(&changed);
        write.things.insert(changed.origin, changed.row);
    }

    pub(crate) fn writes_the_next_request_after(
        &mut self,
        changed: Option<ThingThatChanged>,
        last: Option<LastRequest>,
    ) -> Result<Option<InFlight>, Failure> {
        let mut write = Write {
            targets: mem::take(&mut self.targets_to_write),
            ..Write::default()
        };
        if let Some(changed) = changed {
            self.put(changed, &mut write);
        }
        let in_flight = self.goes_on_to_the_next_request(&mut write)?;
        write.request = match &in_flight {
            Some(in_flight) => NoteOfTheRequest::Is(in_flight.note()),
            None => NoteOfTheRequest::IsTakenOut,
        };
        write.has_ended = in_flight.is_none();
        self.write(write, last)?;
        Ok(in_flight)
    }

    fn goes_on_to_the_next_request(
        &mut self,
        write: &mut Write,
    ) -> Result<Option<InFlight>, Failure> {
        let mut steps = match self.steps.take() {
            Some(steps) => steps,
            None => under_way(
                self.memory.plan_from(&self.memory.standing()?),
                &self.memory,
            ),
        };
        while let Some(mut step) = steps.pop_front() {
            write.migrations.append(&mut step.migrations.clone());
            write.targets.append(&mut step.targets);
            while let Some(planned) = step.operations.pop_front() {
                if planned.operation.is_sent() {
                    let in_flight = self.memory.sent(&planned, &step.last_migration)?;
                    steps.push_front(step);
                    self.steps = Some(steps);
                    return Ok(Some(in_flight));
                }
                let row = self.memory.row_of(&planned, &step.last_migration)?;
                let origin = planned.thing;
                self.put(ThingThatChanged { origin, row }, write);
            }
            for (place, migration) in step.migrations {
                write.migrations.insert(place, migration.carried_out());
            }
        }
        self.steps = Some(steps);
        Ok(None)
    }
}
