#![cfg(test)]

use std::collections::BTreeMap;
use std::time::Duration;

use pleand_engine::{Act, Answer, Failure, Limits, Looking, Reading, Request, Run, Sending, Value};
use pleand_state::OnDrift;
use postgres::Client;

use super::trace::{Kind, Note, State, Trace, Values};
use crate::copies_and_times::statements_that_let_time_pass;
use crate::migrations::Migrations;
use crate::service::Service;
use crate::setting::{self, Setting};

const TICK: Duration = Duration::from_hours(1);

const LIMITS: Limits = Limits {
    to_go_out: TICK,
    on_its_way: Duration::from_mins(90),
    ..setting::LIMITS
};

const HELD: &str = "select 'run ' || run || ' ' || has_ended from pleand.environment
union all
select 'thing ' || address || ' ' || coalesce(fields ->> 'name', fields ->> 'price')
from pleand.things where is_there
union all
select concat_ws(' ', 'request', kind, address, coalesce(
  there -> 0 -> 'value' ->> 'name', there -> 0 -> 'value' ->> 'price', there -> 0 ->> 'value'
)) from pleand.request
union
select 'kept ' || address || ' ' || coalesce(value ->> 'name', value ->> 'price', value #>> '{}')
from pleand.kept where not is_of_the_tool";

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    BetweenTwoActs(Run),
    Reads(Reading),
    Sends(Sending),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum End {
    Good,
    Refused,
    WithoutAnAnswer,
    Replaced,
    Differs,
}

pub struct Replay {
    setting: Setting,
    client: Client,
    migrations: Vec<Migrations>,
    values: Values,
    phases: BTreeMap<String, Phase>,
    late: Option<Request>,
    pub acts: BTreeMap<String, usize>,
    pub ends: BTreeMap<End, usize>,
}

fn line(thing: &str, value: i64) -> String {
    match thing {
        "category" => format!("shop.category cafe24::Category {{ name: \"{value}\" }}"),
        "product" => {
            format!("shop.product cafe24::Product {{ price: {value}, category: shop.category }}")
        }
        _ => panic!("the model has no thing {thing}"),
    }
}

fn value_of(value: &Value) -> i64 {
    match value {
        Value::Text(text) => text.parse().unwrap(),
        Value::Int(number) => *number,
        Value::Bool(_) | Value::Secret(_) | Value::Thing(_) => {
            panic!("{value:?} is no value of the model")
        }
    }
}

fn held_by(service: &Service, (ty, field): (&str, &str)) -> (i64, i64) {
    let held = service.fields_of_each(ty);
    let value = held.last().map_or(0, |fields| value_of(&fields[field]));
    (i64::try_from(held.len()).unwrap(), value)
}

fn end_of(failure: &Failure) -> End {
    match failure {
        Failure::AnotherRunTookOver => End::Replaced,
        Failure::Refused { .. } => End::Refused,
        Failure::NotKnown { .. } => End::WithoutAnAnswer,
        Failure::Differs(_) => End::Differs,
        Failure::Records(_)
        | Failure::RecordsNotRead(_)
        | Failure::RecordsLost { .. }
        | Failure::AnotherRunIsAtWork
        | Failure::MoreThanOneFits { .. }
        | Failure::NotRead { .. } => panic!("{failure}"),
    }
}

fn read(reading: Reading, service: &mut Service) -> Run {
    let answer = service.read(reading.what());
    reading.answered(answer)
}

fn looked(looking: Looking, service: &mut Service) -> Run {
    let found = service.look(looking.request(), looking.since());
    looking.found(found)
}

impl Replay {
    pub fn new(name: &str, on_drift: OnDrift) -> Self {
        let mut setting = Setting::with(name, on_drift);
        setting.limits = LIMITS;
        Self {
            client: setting.database.client(),
            setting,
            migrations: Vec::new(),
            values: Values::new(),
            phases: BTreeMap::new(),
            late: None,
            acts: BTreeMap::new(),
            ends: BTreeMap::new(),
        }
    }

    pub fn go_through(&mut self, trace: &Trace) {
        self.client
            .batch_execute("drop schema if exists pleand cascade")
            .unwrap();
        self.setting.service = Service::empty();
        self.migrations = vec![Migrations::default()];
        self.values = Values::new();
        self.phases.clear();
        self.late = None;
        for (before, after) in trace.states.iter().zip(&trace.states[1..]) {
            if self.migrations.len() == 1 {
                self.merge(before);
            }
            self.do_the_act(before, after);
            *self.acts.entry(after.act.clone()).or_default() += 1;
            self.assert_that_it_is(after);
        }
    }

    fn merge(&mut self, state: &State) {
        for values in state
            .after_each_migration()
            .into_iter()
            .skip(self.migrations.len() - 1)
        {
            let last = self.migrations.last().unwrap();
            let things: Values = values.into_iter().filter(|(_, value)| *value > 0).collect();
            let next = if things == self.values {
                last.clone()
            } else {
                let lines: Vec<String> = things
                    .iter()
                    .map(|(thing, value)| line(thing, *value))
                    .collect();
                let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                last.then("m", &lines)
            };
            self.values = things;
            self.migrations.push(next);
        }
    }

    fn do_the_act(&mut self, before: &State, after: &State) {
        match (after.act.as_str(), after.who()) {
            ("merge", _) => self.merge(after),
            ("tick", _) if before.number_of_the_last_run() == 0 => {}
            ("tick", _) => self
                .client
                .batch_execute(&statements_that_let_time_pass(TICK))
                .unwrap(),
            ("arrive", _) => {
                let late = self.late.take().unwrap();
                self.setting.service.carry_out(&late);
            }
            ("vanish", _) => self.late = None,
            ("edit", _) => self.edit(before, after),
            ("compare", Some(who)) => {
                let mut phase = self.phases.remove(who).unwrap_or_default();
                for _ in 0..before.count_of_the_made() {
                    phase = self.after_a_reading(phase, before.is_replaced(who));
                }
                self.phases.insert(who.to_owned(), phase);
            }
            (act, Some(who)) => {
                let phase = self.phases.remove(who).unwrap_or_default();
                let next = self.next_phase(phase, (act, before.is_replaced(who)));
                self.phases.insert(who.to_owned(), next);
            }
            (act, None) => panic!("nobody does {act}"),
        }
    }

    fn edit(&mut self, before: &State, after: &State) {
        let things = before.things_of_the_service();
        for (thing, (_, value)) in after.things_of_the_service() {
            if things[&thing].1 == value {
                continue;
            }
            let (ty, change) = match thing.as_str() {
                "category" => ("Category", ("name", Value::Text(value.to_string()))),
                _ => ("Product", ("price", Value::Int(value))),
            };
            let number = self.setting.service.numbers_of(ty)[0];
            self.setting.service.is_changed_by_a_person(number, change);
        }
    }

    fn after_a_reading(&mut self, phase: Phase, is_replaced: bool) -> Phase {
        let reading = match phase {
            Phase::Reads(reading) => reading,
            Phase::BetweenTwoActs(run) => match run.next() {
                Ok(Act::Read(reading)) => reading,
                Ok(Act::Look(_) | Act::Wait(_) | Act::Send(_) | Act::End) => {
                    panic!("the run does not read")
                }
                Err(failure) => {
                    assert!(is_replaced, "{failure}");
                    return self.ended(end_of(&failure));
                }
            },
            Phase::Idle if is_replaced => return Phase::Idle,
            Phase::Idle | Phase::Sends(_) => panic!("there is nothing that reads"),
        };
        Phase::BetweenTwoActs(read(reading, &mut self.setting.service))
    }

    fn next_phase(&mut self, phase: Phase, (act, is_replaced): (&str, bool)) -> Phase {
        match (act, phase) {
            ("cut", _) => Phase::Idle,
            ("begin", Phase::Idle) => {
                let records = self.setting.read(self.migrations.last().unwrap()).unwrap();
                assert_eq!(records.time_to_wait(LIMITS), None);
                Phase::BetweenTwoActs(records.begin(LIMITS).unwrap())
            }
            ("look", Phase::BetweenTwoActs(run)) => match run.next() {
                Ok(Act::Look(looking)) => {
                    Phase::BetweenTwoActs(looked(looking, &mut self.setting.service))
                }
                Ok(Act::Read(reading)) => {
                    Phase::BetweenTwoActs(read(reading, &mut self.setting.service))
                }
                Ok(Act::Wait(_) | Act::Send(_) | Act::End) => panic!("the run does not look"),
                Err(failure) => self.ended(end_of(&failure)),
            },
            ("read", phase) => self.after_a_reading(phase, is_replaced),
            ("write", Phase::BetweenTwoActs(run)) => self.after_the_write(run, is_replaced),
            ("write", Phase::Reads(reading)) if is_replaced => {
                let run = read(reading, &mut self.setting.service);
                self.after_the_write(run, is_replaced)
            }
            ("write", Phase::Sends(sending)) => {
                self.after_the_write(sending.did_not_go_out(), is_replaced)
            }
            ("write" | "look", Phase::Idle) if is_replaced => Phase::Idle,
            ("answer" | "refuse" | "lose", Phase::Sends(sending)) => {
                let request = sending.request_within_its_time().unwrap().clone();
                let answer = match act {
                    "answer" => self.setting.service.carry_out(&request),
                    "refuse" => Answer::Refused("no".to_owned()),
                    _ => {
                        self.late = Some(request);
                        Answer::NotKnown
                    }
                };
                Phase::BetweenTwoActs(sending.answered(answer))
            }
            (act, Phase::Idle) => panic!("a run that is not there does {act}"),
            (act, Phase::BetweenTwoActs(_)) => panic!("a run does {act} between two acts"),
            (act, Phase::Sends(_)) => panic!("a run that sends does {act}"),
            (act, Phase::Reads(_)) => panic!("a run that reads does {act}"),
        }
    }

    fn after_the_write(&mut self, run: Run, is_replaced: bool) -> Phase {
        match run.next() {
            Ok(Act::Send(sending)) => Phase::Sends(sending),
            Ok(Act::End) => self.ended(End::Good),
            Ok(Act::Look(looking)) if is_replaced => {
                let run = looked(looking, &mut self.setting.service);
                self.after_the_write(run, is_replaced)
            }
            Ok(Act::Read(reading)) if is_replaced => {
                let run = read(reading, &mut self.setting.service);
                self.after_the_write(run, is_replaced)
            }
            Ok(Act::Read(reading)) => Phase::Reads(reading),
            Ok(Act::Look(_) | Act::Wait(_)) => panic!("the run writes nothing"),
            Err(failure) => {
                let end = end_of(&failure);
                assert_eq!(end == End::Replaced, is_replaced, "{failure}");
                self.ended(end)
            }
        }
    }

    fn ended(&mut self, end: End) -> Phase {
        *self.ends.entry(end).or_default() += 1;
        Phase::Idle
    }

    fn assert_that_it_is(&mut self, state: &State) {
        let service = &self.setting.service;
        let things = BTreeMap::from([
            (
                "category".to_owned(),
                held_by(service, ("Category", "name")),
            ),
            ("product".to_owned(), held_by(service, ("Product", "price"))),
        ]);
        assert_eq!(things, state.things_of_the_service(), "{state:?}");

        let number = state.number_of_the_last_run();
        if number == 0 {
            assert!(!self.setting.database.has_the_schema());
            return;
        }
        let rows = self.client.query(HELD, &[]).unwrap();
        let mut held: Vec<String> = rows.iter().map(|row| row.get(0)).collect();
        held.sort();
        let mut wanted: Vec<String> = state
            .things_of_the_records()
            .iter()
            .map(|(thing, value)| format!("thing shop.{thing} {value}"))
            .collect();
        wanted.push(format!("run {number} {}", state.records.has_ended));
        if let Note::Requested(request) = &state.records.request {
            let kind = match request.kind {
                Kind::Making(_) => "create",
                Kind::Change(_) => "update",
                Kind::Deletion(_) => "delete",
            };
            let there = request.there().map(|value| format!(" {value}"));
            let there = there.unwrap_or_default();
            wanted.push(format!("request {kind} shop.{}{there}", request.thing));
        }
        wanted.extend(
            state
                .kept()
                .map(|(thing, value)| format!("kept shop.{thing} {value}")),
        );
        wanted.sort();
        assert_eq!(held, wanted, "{state:?}");
    }
}
