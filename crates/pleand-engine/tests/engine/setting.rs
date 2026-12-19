#![cfg(test)]

use std::num::NonZeroUsize;
use std::time::Duration;

use pleand_engine::{
    authorities_of_the_web, Act, AddressOfTheRecords, Answer, EnvironmentOfTheRecords, Failure,
    Limits, Reading, Request, Run, Sending, Store, Value, Waiting,
};
use pleand_state::{Environment, FieldOfAThing, OnDrift, Target};

use crate::database::Database;
use crate::migrations::Migrations;
use crate::service::{in_short, Service};

pub const VARIABLE: &str = "DEVELOP_RECORDS_URL";

pub const LIMITS: Limits = Limits {
    to_go_out: Duration::from_mins(1),
    on_its_way: Duration::from_mins(2),
    age_of_a_reading: Duration::from_mins(1),
    things_of_a_reading: NonZeroUsize::new(100).unwrap(),
};

const KEPT: &str = "select concat_ws(' ', address, field,
    case when is_secret then 'was a secret' else value::text end,
    case when is_of_the_tool then 'of the tool' when not is_of_the_tool then 'of a person' end,
    migration)
from pleand.kept order by place";

#[derive(Debug)]
pub enum Fate {
    Answered,
    Refused(&'static str),
    LostOnItsWay,
    WithoutAnAnswer,
    CutBefore,
    CutAfter,
}

#[derive(Debug)]
pub enum Stop {
    Failure(Failure),
    Cut,
}

pub struct Setting {
    pub database: Database,
    pub environment: Environment,
    pub service: Service,
    pub limits: Limits,
}

pub fn shop() -> Target {
    Target {
        name: "shop".to_owned(),
        provider: "cafe24".to_owned(),
        ty: "Shop".to_owned(),
        fields: vec![
            (
                "mall".to_owned(),
                FieldOfAThing::Text("test-mall".to_owned()),
            ),
            (
                "app".to_owned(),
                FieldOfAThing::Secret("CAFE24_APP".to_owned()),
            ),
        ],
    }
}

pub fn environment(name: &str) -> Environment {
    Environment {
        name: name.to_owned(),
        variable_of_the_records: VARIABLE.to_owned(),
        on_drift: OnDrift::Fail,
        targets: vec![shop()],
    }
}

pub fn store_at(address: &str) -> Store {
    let address = AddressOfTheRecords::read(VARIABLE, Some(address.into())).unwrap();
    address.connected(authorities_of_the_web()).unwrap()
}

pub fn read_in(
    database: &Database,
    environment: Environment,
    migrations: &Migrations,
) -> Result<EnvironmentOfTheRecords, Failure> {
    EnvironmentOfTheRecords::read(
        store_at(&database.address()),
        environment,
        migrations.past(),
    )
}

impl Stop {
    pub fn message(&self) -> String {
        match self {
            Self::Failure(failure) => failure.to_string(),
            Self::Cut => "the run was cut".to_owned(),
        }
    }
}

pub fn sending(run: Run) -> Sending {
    match run.next().unwrap() {
        Act::Send(sending) => sending,
        Act::Wait(_) | Act::Look(_) | Act::Read(_) | Act::End => panic!("the run sends nothing"),
    }
}

pub fn waiting(run: Run) -> Waiting {
    match run.next().unwrap() {
        Act::Wait(waiting) => waiting,
        Act::Send(_) | Act::Look(_) | Act::Read(_) | Act::End => panic!("the run does not wait"),
    }
}

pub fn reading(run: Run) -> Reading {
    match run.next().unwrap() {
        Act::Read(reading) => reading,
        Act::Wait(_) | Act::Look(_) | Act::Send(_) | Act::End => panic!("the run reads nothing"),
    }
}

pub fn message_of_the_end(run: Run) -> String {
    match run.next() {
        Ok(_) => panic!("the run goes on"),
        Err(failure) => failure.to_string(),
    }
}

impl Setting {
    pub fn new(name: &str) -> Self {
        Self {
            database: Database::named(name),
            environment: environment("develop"),
            service: Service::empty(),
            limits: LIMITS,
        }
    }

    pub fn read(&self, migrations: &Migrations) -> Result<EnvironmentOfTheRecords, Failure> {
        read_in(&self.database, self.environment.clone(), migrations)
    }

    pub fn begun(&self, migrations: &Migrations) -> Run {
        let records = self.read(migrations).unwrap();
        if let Some(time) = records.time_to_wait(self.limits) {
            self.database.let_time_pass(time);
            return self.read(migrations).unwrap().begin(self.limits).unwrap();
        }
        records.begin(self.limits).unwrap()
    }

    pub fn with(name: &str, on_drift: OnDrift) -> Self {
        let mut setting = Self::new(name);
        setting.environment.on_drift = on_drift;
        setting
    }

    fn number_of(&self, address: &str) -> i64 {
        let query = format!("select assigned ->> 'number' from pleand.things where address = '{address}' and is_there");
        self.database.one(&query).parse().unwrap()
    }

    pub fn a_person_sets(&mut self, address: &str, change: (&str, Value)) {
        let number = self.number_of(address);
        self.service.is_changed_by_a_person(number, change);
    }

    pub fn a_person_deletes(&mut self, address: &str) {
        let number = self.number_of(address);
        self.service.loses(number);
    }

    pub fn fields_of(&self, address: &str) -> String {
        let query = format!("select fields::text from pleand.things where address = '{address}'");
        self.database.one(&query)
    }

    pub fn read_before_a_request(&mut self, mut run: Run) -> Sending {
        loop {
            run = match run.next().unwrap() {
                Act::Read(reading) => {
                    let answer = self.service.read(reading.what());
                    reading.answered(answer)
                }
                Act::Send(sending) => return sending,
                Act::Wait(_) | Act::Look(_) | Act::End => panic!("the run sends nothing"),
            }
        }
    }

    pub fn after_one_request(&mut self, run: Run) -> Run {
        let sending = self.read_before_a_request(run);
        let request = sending.request_within_its_time().unwrap().clone();
        sending.answered(self.service.carry_out(&request))
    }

    pub fn starts_at_once(&self, migrations: &Migrations) {
        let records = self.read(migrations).unwrap();
        assert_eq!(records.time_to_wait(self.limits), None);
    }

    pub fn message_of_a_run(&mut self, migrations: &Migrations) -> String {
        self.carry_out(migrations).unwrap_err().message()
    }

    pub fn kept(&self) -> Vec<String> {
        self.database.column(KEPT)
    }

    pub fn carry_out(&mut self, migrations: &Migrations) -> Result<(), Stop> {
        self.carry_out_with(migrations, |_| Fate::Answered)
    }

    pub fn carry_out_with(
        &mut self,
        migrations: &Migrations,
        fate: impl FnMut(&Request) -> Fate,
    ) -> Result<(), Stop> {
        let run = self.begun(migrations);
        self.go_on(run, fate)
    }

    pub fn copy(&self, name: &str) -> Self {
        Self {
            database: self.database.copy(name),
            environment: self.environment.clone(),
            service: self.service.clone(),
            limits: self.limits,
        }
    }

    pub fn stopped_at(&mut self, migrations: &Migrations, (request, fate): (&str, Fate)) -> Stop {
        let (wanted, mut fate) = (request, Some(fate));
        let stopped = self.carry_out_with(migrations, |request| {
            if in_short(request) == wanted {
                fate.take().unwrap()
            } else {
                Fate::Answered
            }
        });
        assert!(fate.is_none());
        stopped.unwrap_err()
    }

    pub fn go_on(
        &mut self,
        mut run: Run,
        mut fate: impl FnMut(&Request) -> Fate,
    ) -> Result<(), Stop> {
        loop {
            run = match run.next().map_err(Stop::Failure)? {
                Act::End => return Ok(()),
                Act::Wait(waiting) => {
                    self.database.let_time_pass(waiting.time());
                    waiting.is_over()
                }
                Act::Look(looking) => {
                    let found = self.service.look(looking.request(), looking.since());
                    looking.found(found)
                }
                Act::Read(reading) => {
                    let answer = self.service.read(reading.what());
                    reading.answered(answer)
                }
                Act::Send(sending) => {
                    let Some(request) = sending.request_within_its_time().cloned() else {
                        run = sending.did_not_go_out();
                        continue;
                    };
                    let answer = self.answer_to(&request, &fate(&request))?;
                    sending.answered(answer)
                }
            };
        }
    }

    fn answer_to(&mut self, request: &Request, fate: &Fate) -> Result<Answer, Stop> {
        match fate {
            Fate::Answered => Ok(self.service.carry_out(request)),
            Fate::Refused(words) => Ok(Answer::Refused((*words).to_owned())),
            Fate::LostOnItsWay => Ok(Answer::NotKnown),
            Fate::WithoutAnAnswer => {
                self.service.carry_out(request);
                Ok(Answer::NotKnown)
            }
            Fate::CutBefore => Err(Stop::Cut),
            Fate::CutAfter => {
                self.service.carry_out(request);
                Err(Stop::Cut)
            }
        }
    }
}

pub fn message_of_the_refusal(read: Result<EnvironmentOfTheRecords, Failure>) -> String {
    match read {
        Ok(_) => panic!("the records were taken"),
        Err(failure) => failure.to_string(),
    }
}

pub fn message_of_the_refusal_to_begin(begun: Result<Run, Failure>) -> String {
    match begun {
        Ok(_) => panic!("the run begins"),
        Err(failure) => failure.to_string(),
    }
}
