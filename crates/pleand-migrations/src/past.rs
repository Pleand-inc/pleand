use std::collections::HashMap;

use crate::folder::{FaultOfTheFolder, Folder, History, MigrationFile, Problem};
use crate::lives::Lives;
use crate::operation::{Migration, Operation};
use crate::reading::{operations_in, OperationInAFile};
use crate::snapshot::SNAPSHOT;
use crate::timeline::Step;

pub struct Past {
    migrations: Vec<Migration>,
    lives: Lives,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub migrations: Vec<String>,
    pub operations_one_by_one: usize,
    pub steps: Vec<Vec<Operation>>,
}

impl Past {
    pub fn of(folder: &Folder, history: &History) -> Result<Self, FaultOfTheFolder> {
        let files: HashMap<&str, &[u8]> = folder
            .migrations
            .iter()
            .map(|file| (file.name.as_str(), file.bytes.as_slice()))
            .collect();
        let mut past = Self {
            migrations: Vec::new(),
            lives: Lives::default(),
        };
        for name in history.names_of_the_migrations() {
            files
                .get(name)
                .ok_or(Problem::Missing)
                .and_then(|bytes| past.go_through(name, bytes))
                .map_err(|problem| FaultOfTheFolder {
                    file: MigrationFile::path(name),
                    problem,
                })?;
        }
        match past.lives.first_difference_from(history.things()) {
            Some(address) => Err(FaultOfTheFolder {
                file: SNAPSHOT.to_owned(),
                problem: Problem::NotWhatTheMigrationsGive { address },
            }),
            None => Ok(past),
        }
    }

    fn go_through(&mut self, name: &str, bytes: &[u8]) -> Result<(), Problem> {
        let in_the_file = operations_in(bytes, name, self.name_of_the_last())?;
        self.lives.begin_a_migration();
        let mut operations = Vec::new();
        for OperationInAFile { operation, word } in in_the_file {
            self.lives
                .carry_out(&operation)
                .map_err(|misfit| Problem::DoesNotFit {
                    misfit: Box::new(misfit),
                    span: word,
                })?;
            operations.push(operation);
        }
        self.migrations.push(Migration {
            name: name.to_owned(),
            operations,
        });
        Ok(())
    }

    #[must_use]
    pub fn name_of_the_last(&self) -> Option<&str> {
        self.migrations.last().map(|last| last.name.as_str())
    }

    #[must_use]
    pub fn plan_after(&self, migration: Option<&str>) -> Option<Plan> {
        let moment = match migration {
            Some(name) => self.migrations.iter().position(|one| one.name == name)? + 1,
            None => 0,
        };
        let to_carry_out = self.migrations.get(moment..)?;
        Some(Plan {
            migrations: to_carry_out.iter().map(|one| one.name.clone()).collect(),
            operations_one_by_one: to_carry_out.iter().map(|one| one.operations.len()).sum(),
            steps: self
                .lives
                .steps_after(moment)
                .into_iter()
                .map(|step| self.operations_in(step))
                .collect(),
        })
    }

    fn operations_in(&self, step: Step) -> Vec<Operation> {
        match self.migrations.get(step.start..step.end) {
            Some([only]) => only.operations.clone(),
            Some(_) | None => self.lives.operations_in(step),
        }
    }
}
