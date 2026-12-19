use std::collections::{BTreeMap, VecDeque};
use std::mem;
use std::time::Duration;

use pleand_migrations::Origin;
use pleand_state::OnDrift;

use crate::clock::Clock;
use crate::comparison::{Comparison, Group};
use crate::environment::Limits;
use crate::failure::{Failure, LastRequest};
use crate::memory::{InFlight, Memory};
use crate::reading::{ThingRead, ThingToRead};
use crate::rows::{Assigned, ThingRow};
use crate::store::Store;
use crate::there::{Kept, WhatWasThere};
use crate::work::{Deed, Step, Work};
use crate::write::{NoteOfTheRequest, Write};

struct ReadBefore {
    at: Clock,
    thing: Option<ThingRead>,
}

pub(crate) enum Turn {
    Reads(Group),
    Sends(Box<InFlight>),
    Fails(Failure),
    Ends,
}

enum Way {
    Reads,
    Sends(Box<InFlight>),
    Fails(Failure),
    PassesOver,
}

pub(crate) struct Carrying {
    store: Store,
    number: i64,
    limits: Limits,
    memory: Memory,
    steps: Option<VecDeque<Step>>,
    comparison: Comparison,
    readings: BTreeMap<Origin, ReadBefore>,
}

impl Carrying {
    pub(crate) fn begun((store, number): (Store, i64), limits: Limits, memory: Memory) -> Self {
        Self {
            store,
            number,
            limits,
            memory,
            steps: None,
            comparison: Comparison::default(),
            readings: BTreeMap::new(),
        }
    }

    pub(crate) fn limits(&self) -> Limits {
        self.limits
    }

    pub(crate) fn time_until_the_request_is_over(&mut self) -> Result<Option<Duration>, Failure> {
        let age = self.store.age_of_the_request()?;
        let left = self.limits.of_a_request().checked_sub(age);
        Ok(left.filter(|left| !left.is_zero()))
    }

    pub(crate) fn write(&mut self, write: Write, last: Option<LastRequest>) -> Result<(), Failure> {
        match self.store.write(self.number, write) {
            Ok(true) => Ok(()),
            Ok(false) => Err(Failure::AnotherRunTookOver),
            Err(reason) => Err(Failure::RecordsLost { reason, last }),
        }
    }

    fn put(&mut self, (thing, row): (Origin, ThingRow), write: &mut Write) {
        self.memory.take(&thing, &row);
        write.things.insert(thing, row);
    }

    pub(crate) fn carried_out(
        &mut self,
        in_flight: InFlight,
        (assigned, kept): (Option<Assigned>, Kept),
    ) -> Write {
        let mut write = Write {
            request: NoteOfTheRequest::IsTakenOut,
            kept,
            ..Write::default()
        };
        let mut row = in_flight.row;
        if let Some(assigned) = assigned {
            row.assigned = assigned;
        }
        self.readings.remove(&in_flight.origin);
        if let Some(step) = self.steps.as_mut().and_then(VecDeque::front_mut) {
            step.works.pop_front();
        }
        self.put((in_flight.origin, row), &mut write);
        write
    }

    pub(crate) fn forget_the_reading_of(&mut self, thing: &Origin) {
        self.readings.remove(thing);
    }

    pub(crate) fn group_to_find_out(in_flight: &InFlight) -> Group {
        let request = &in_flight.request;
        let thing = ThingToRead {
            address: request.address.clone(),
            assigned: in_flight.row.assigned.clone(),
            fields: in_flight.there.fields_to_look_at(),
            wants_the_whole: false,
        };
        Group::of(
            &(request.address.target.clone(), request.ty.clone()),
            vec![(in_flight.origin.clone(), thing)],
        )
    }

    fn prepare(&mut self) -> Result<(), Failure> {
        let plan = self.memory.plan_from(&self.memory.standing()?);
        let steps: VecDeque<Step> = plan
            .steps
            .into_iter()
            .map(|step| self.memory.step_of(step))
            .collect();
        if self.memory.on_drift() != OnDrift::Ignore {
            let mut first_works: BTreeMap<&Origin, &Work> = BTreeMap::new();
            for work in steps.iter().flat_map(|step| &step.works) {
                first_works.entry(&work.thing).or_insert(work);
            }
            self.comparison.left = self
                .memory
                .groups_to_compare(&first_works, self.limits.things_of_a_reading);
        }
        self.steps = Some(steps);
        Ok(())
    }

    pub(crate) fn next_to_compare(&mut self) -> Result<Option<Group>, Failure> {
        if self.steps.is_none() {
            self.prepare()?;
        }
        Ok(self.comparison.left.pop_front())
    }

    pub(crate) fn takes(&mut self, (group, things): (&Group, Vec<Option<ThingRead>>)) {
        let at = Clock::started();
        for (origin, thing) in group.origins.iter().zip(things) {
            self.readings
                .insert(origin.clone(), ReadBefore { at, thing });
        }
    }

    pub(crate) fn compares(&mut self, group: &Group) -> Result<(), Failure> {
        for (origin, asked) in group.origins.iter().zip(&group.what.things) {
            let read = self.readings.get(origin);
            let read = read.and_then(|read| read.thing.as_ref());
            let managed = self.memory.managed(origin);
            let differences = managed.differences_from(&asked.address, read);
            self.comparison.takes(origin, differences);
        }
        if self.comparison.left.is_empty() {
            let comparison = mem::take(&mut self.comparison);
            let mut fields = comparison.fields_to_write_back(self.memory.on_drift())?;
            let steps = self.steps.get_or_insert_default();
            for work in steps
                .front_mut()
                .into_iter()
                .flat_map(|step| &mut step.works)
            {
                work.writes_back_too(&mut fields);
            }
            let works: VecDeque<Work> = fields
                .into_iter()
                .filter_map(|(thing, fields)| self.memory.write_back(&thing, fields))
                .collect();
            if !works.is_empty() {
                steps.push_front(Step {
                    works,
                    ..Step::default()
                });
            }
        }
        Ok(())
    }

    fn reading_for(&self, work: &Work) -> Option<&ReadBefore> {
        let asked = self.memory.to_read_for(work)?;
        self.readings.get(&work.thing).filter(|read| {
            let holds_it = read.thing.as_ref().is_none_or(|thing| {
                asked
                    .fields
                    .iter()
                    .all(|name| thing.fields.contains_key(name))
                    && (thing.whole.is_some() || !asked.wants_the_whole)
            });
            holds_it && read.at.is_within(self.limits.age_of_a_reading)
        })
    }

    fn group_for(&self, first: &Work, works: &VecDeque<Work>) -> Group {
        let of = (first.state.address.target.clone(), first.state.ty.clone());
        let things = works
            .iter()
            .filter(|work| work.state.address.target == of.0 && work.state.ty == of.1)
            .filter(|work| self.reading_for(work).is_none())
            .filter_map(|work| Some((work.thing.clone(), self.memory.to_read_for(work)?)))
            .take(self.limits.things_of_a_reading.get());
        Group::of(&of, things.collect())
    }

    fn way_of(&self, work: &Work) -> Result<Way, Failure> {
        let in_flight = self.memory.sent(work, WhatWasThere::nothing())?;
        match work.deed {
            Deed::NoRequest => return Ok(Way::PassesOver),
            Deed::Create => return Ok(Way::Sends(Box::new(in_flight))),
            Deed::Update(_) | Deed::Delete => {}
        }
        let Some(read) = self.reading_for(work) else {
            return Ok(Way::Reads);
        };
        let managed = self.memory.managed(&work.thing);
        let Some(thing) = &read.thing else {
            return Ok(if managed.is_there_in_the_end {
                let gone = managed.differences_from(&work.state.address, None);
                Way::Fails(Failure::Differs(gone))
            } else {
                Way::PassesOver
            });
        };
        if self.memory.on_drift() == OnDrift::Fail {
            let differences = managed.differences_from(&work.state.address, Some(thing));
            if !differences.is_empty() {
                return Ok(Way::Fails(Failure::Differs(differences)));
            }
        }
        Ok(Way::Sends(Box::new(InFlight {
            there: self.memory.what_was_there(work, thing.clone()),
            read_at: Some(read.at),
            ..in_flight
        })))
    }

    pub(crate) fn next_turn(&mut self, write: &mut Write) -> Result<Turn, Failure> {
        let mut steps = self.steps.take().unwrap_or_default();
        let turn = self.next_turn_in(&mut steps, write);
        self.steps = Some(steps);
        turn
    }

    fn next_turn_in(
        &mut self,
        steps: &mut VecDeque<Step>,
        write: &mut Write,
    ) -> Result<Turn, Failure> {
        while let Some(step) = steps.front_mut() {
            let Some(work) = step.works.front() else {
                step.ends(write);
                steps.pop_front();
                continue;
            };
            match self.way_of(work)? {
                Way::Reads => return Ok(Turn::Reads(self.group_for(work, &step.works))),
                Way::Fails(failure) => return Ok(Turn::Fails(failure)),
                Way::Sends(in_flight) => {
                    step.begins(write);
                    return Ok(Turn::Sends(in_flight));
                }
                Way::PassesOver => {
                    let changed = (work.thing.clone(), self.memory.row_of(work)?);
                    step.begins(write);
                    step.works.pop_front();
                    self.put(changed, write);
                }
            }
        }
        Ok(Turn::Ends)
    }
}
