#![cfg(test)]

use std::time::Duration;

use pleand_engine::{
    authorities_of_the_web, Act, AddressOfTheRecords, Answer, EnvironmentOfTheRecords, Failure,
    Request, Run, Sending, Store, Times, Waiting,
};
use pleand_state::{Environment, FieldOfAThing, Target};

use crate::database::Database;
use crate::migrations::Migrations;
use crate::service::{in_short, Service};

pub const VARIABLE: &str = "DEVELOP_RECORDS_URL";

pub const TIMES: Times = Times {
    to_go_out: Duration::from_secs(60),
    on_its_way: Duration::from_secs(120),
};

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
    pub times: Times,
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
        Act::Wait(_) | Act::Look(_) | Act::End => panic!("the run sends nothing"),
    }
}

pub fn waiting(run: Run) -> Waiting {
    match run.next().unwrap() {
        Act::Wait(waiting) => waiting,
        Act::Send(_) | Act::Look(_) | Act::End => panic!("the run does not wait"),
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
            times: TIMES,
        }
    }

    pub fn read(&self, migrations: &Migrations) -> Result<EnvironmentOfTheRecords, Failure> {
        read_in(&self.database, self.environment.clone(), migrations)
    }

    pub fn begun(&self, migrations: &Migrations) -> Run {
        let records = self.read(migrations).unwrap();
        if let Some(time) = records.time_to_wait(self.times) {
            self.database.let_time_pass(time);
            return self.read(migrations).unwrap().begin(self.times).unwrap();
        }
        records.begin(self.times).unwrap()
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
            times: self.times,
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
