#![cfg(test)]

use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use pleand_engine::{
    authorities_of_the_web, Act, AddressOfTheRecords, Answer, AnswerOfAReading, Assigned,
    EnvironmentOfTheRecords, Found, Limits, Part, ThingOfTheService, WhatToRead,
};
use pleand_migrations::{Folder, History, MigrationFile, Past, SNAPSHOT, SUM};
use pleand_state::{Environment, FieldOfAThing, OnDrift, Target};

use crate::database::Database;
use crate::helpers::{copy_of_the_example, folder_of_the_test, run, run_of, write};
use crate::runs::Run;

pub const VARIABLE: &str = "DEVELOP_RECORDS_URL";

const LIMITS: Limits = Limits {
    to_go_out: Duration::from_mins(1),
    on_its_way: Duration::from_mins(1),
    age_of_a_reading: Duration::from_mins(1),
    things_of_a_reading: NonZeroUsize::MIN,
};

const STATE_OF_THE_FIRST_MIGRATION: &str = r#"let tops = cafe24::Category { name: "상의" }
manage shop {
  tops,
  shirt: cafe24::Product { code: "SHIRT", name: "기본 셔츠", price: 12000, category: tops },
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Refused,
    WithoutAnAnswer,
    Cut,
}

pub struct Shop {
    pub database: Database,
    environment: Environment,
    next_number: i64,
}

fn past_in(project: &Path) -> Past {
    let folder = project.join("migrations");
    let mut names: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .filter_map(|entry| {
            let file = entry.unwrap().file_name().into_string().unwrap();
            Some(file.strip_suffix(MigrationFile::ENDING)?.to_owned())
        })
        .collect();
    names.sort();
    let migrations = names.into_iter().map(|name| MigrationFile {
        bytes: fs::read(folder.join(format!("{name}{}", MigrationFile::ENDING))).unwrap(),
        name,
    });
    let folder = Folder {
        migrations: migrations.collect(),
        snapshot: Some(fs::read(folder.join(SNAPSHOT)).unwrap()),
        sum: Some(fs::read(folder.join(SUM)).unwrap()),
    };
    Past::of(&folder, &History::of(&folder).unwrap()).unwrap_or_else(|fault| panic!("{fault}"))
}

fn as_empty(what: &WhatToRead) -> AnswerOfAReading {
    let things = what.things.iter().map(|thing| {
        let empty = |name: &String| (name.clone(), Found::Empty);
        Some(ThingOfTheService {
            fields: thing.fields.iter().map(empty).collect(),
            whole: thing.wants_the_whole.then(|| "{}".to_owned()),
        })
    });
    AnswerOfAReading::Things(things.collect())
}

fn target(name: &str) -> Target {
    let mall = FieldOfAThing::Text("test-mall".to_owned());
    let app = FieldOfAThing::Secret("CAFE24_APP".to_owned());
    Target {
        name: name.to_owned(),
        provider: "cafe24".to_owned(),
        ty: "Shop".to_owned(),
        fields: vec![("mall".to_owned(), mall), ("app".to_owned(), app)],
    }
}

pub fn example(test: &str) -> PathBuf {
    let folder = folder_of_the_test(test);
    copy_of_the_example(&folder);
    folder
}

pub fn first_of_the_example(test: &str) -> PathBuf {
    let folder = example(test);
    let first = folder.join("migrations/0001_first.migration");
    let written = fs::read(&first).unwrap();
    fs::remove_dir_all(folder.join("migrations")).unwrap();
    write(&folder, &[("main.pleand", STATE_OF_THE_FIRST_MIGRATION)]);
    assert_eq!(run(&folder, &["generate", "--name", "first"]).err, "");
    assert_eq!(fs::read(&first).unwrap(), written);
    folder
}

pub fn planned_at(project: &Path, address: &str) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_pleand"))
        .args(["plan", "--env", "develop"])
        .current_dir(project)
        .env(VARIABLE, address)
        .output()
        .unwrap();
    run_of(output)
}

impl Shop {
    pub fn new(name: &str) -> Self {
        Self::with(name, &["shop"])
    }

    pub fn with(name: &str, targets: &[&str]) -> Self {
        Self {
            database: Database::named(name),
            environment: Environment {
                name: "develop".to_owned(),
                variable_of_the_records: VARIABLE.to_owned(),
                on_drift: OnDrift::Ignore,
                targets: targets.iter().map(|name| target(name)).collect(),
            },
            next_number: 1,
        }
    }

    pub fn planned(&self, project: &Path) -> Run {
        planned_at(project, &self.database.address())
    }

    pub fn carry_out(&mut self, project: &Path) {
        assert!(!self.stops(project, |_| None));
    }

    pub fn stop_at(&mut self, project: &Path, (wanted, stop): (&str, Stop)) {
        assert!(self.stops(project, |request| (request == wanted).then_some(stop)));
    }

    fn stops(&mut self, project: &Path, stop_at: impl Fn(&str) -> Option<Stop>) -> bool {
        let address = AddressOfTheRecords::read(VARIABLE, Some(self.database.address().into()));
        let store = address
            .unwrap()
            .connected(authorities_of_the_web())
            .unwrap();
        let records =
            EnvironmentOfTheRecords::read(store, self.environment.clone(), past_in(project))
                .unwrap();
        let mut run = records.begin(LIMITS).unwrap();
        loop {
            let sending = match run.next() {
                Ok(Act::Send(sending)) => sending,
                Ok(Act::Read(reading)) => {
                    let answer = as_empty(reading.what());
                    run = reading.answered(answer);
                    continue;
                }
                Ok(Act::End) => return false,
                Ok(Act::Wait(_) | Act::Look(_)) => panic!("a run before this one was cut"),
                Err(_) => return true,
            };
            let request = sending.request_within_its_time().unwrap();
            let answer = match stop_at(&format!("{} {}", request.kind(), request.address)) {
                Some(Stop::Refused) => Answer::Refused("no".to_owned()),
                Some(Stop::WithoutAnAnswer) => Answer::NotKnown,
                Some(Stop::Cut) => return true,
                None => {
                    let number = Part::Int(self.next_number);
                    self.next_number += 1;
                    Answer::CarriedOut(Assigned([("number".to_owned(), number)].into()))
                }
            };
            run = sending.answered(answer);
        }
    }
}
