use std::collections::{HashMap, HashSet};

use crate::folder::{FaultOfTheFolder, Folder, History, MigrationFile, Problem};
use crate::folding::{Folded, Folding};
use crate::lives::{Lives, Value};
use crate::plan::{FieldOfAPlan, OperationOfAPlan, Origin, Plan, StateOfAThing, StepOfAPlan};
use crate::reading::{operations_in, OperationInAFile};
use crate::snapshot::SNAPSHOT;
use crate::standing::{
    MigrationOfTheRecords, RecordsDoNotFit, RecordsOfAnEnvironment, Standing, ThingOfTheRecords,
};
use crate::starts::Starts;
use crate::sum::Line;
use crate::timeline::Step;

struct Entry {
    line: Line,
    count_of_the_operations: usize,
}

#[derive(Default)]
pub struct Past {
    migrations: Vec<Entry>,
    lives: Lives,
}

impl Past {
    pub fn of(folder: &Folder, history: &History) -> Result<Self, FaultOfTheFolder> {
        let files: HashMap<&str, &[u8]> = folder
            .migrations
            .iter()
            .map(|file| (file.name.as_str(), file.bytes.as_slice()))
            .collect();
        let mut past = Self::default();
        for line in history.lines_of_the_migrations() {
            files
                .get(line.name.as_str())
                .ok_or(Problem::Missing)
                .and_then(|bytes| past.go_through(line, bytes))
                .map_err(|problem| FaultOfTheFolder {
                    file: MigrationFile::path(&line.name),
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

    fn go_through(&mut self, line: &Line, bytes: &[u8]) -> Result<(), Problem> {
        let in_the_file = operations_in(bytes, &line.name, self.name_of_the_last())?;
        self.lives.begin_a_migration();
        let count_of_the_operations = in_the_file.len();
        for OperationInAFile { operation, word } in in_the_file {
            self.lives
                .carry_out(&operation)
                .map_err(|misfit| Problem::DoesNotFit {
                    misfit: Box::new(misfit),
                    span: word,
                })?;
        }
        self.migrations.push(Entry {
            line: line.clone(),
            count_of_the_operations,
        });
        Ok(())
    }

    fn name_after(&self, moment: usize) -> Option<&str> {
        let entry = self.migrations.get(moment.checked_sub(1)?)?;
        Some(&entry.line.name)
    }

    fn moment_after(&self, migration: &str) -> Option<usize> {
        let mut names = self.migrations.iter().map(|entry| &entry.line.name);
        Some(names.position(|name| name == migration)? + 1)
    }

    #[must_use]
    pub fn name_of_the_last(&self) -> Option<&str> {
        self.name_after(self.migrations.len())
    }

    #[must_use]
    pub fn place_and_hash_of(&self, migration: &str) -> Option<(usize, &str)> {
        let moment = self.moment_after(migration)?;
        let entry = self.migrations.get(moment.checked_sub(1)?)?;
        Some((moment, &entry.line.hash))
    }

    #[must_use]
    pub fn standing_after(&self, migration: Option<&str>) -> Option<Standing> {
        let moment = match migration {
            Some(name) => self.moment_after(name)?,
            None => 0,
        };
        Some(Standing {
            starts: Starts::at(moment),
        })
    }

    pub fn standing_of(
        &self,
        records: &RecordsOfAnEnvironment,
    ) -> Result<Standing, RecordsDoNotFit> {
        self.fits_the_migrations(&records.migrations)?;
        let carried_out = records
            .migrations
            .iter()
            .take_while(|one| one.is_carried_out);
        let last = carried_out.count();
        let mut starts = Starts::at(last);
        let mut ids = HashSet::new();
        for thing in &records.things {
            let (id, after) = self
                .moment_of(thing, records.migrations.len())
                .ok_or_else(|| RecordsDoNotFit::NoMigrationMakes {
                    address: thing.address.clone(),
                })?;
            ids.insert(id);
            self.is_there_as_it_says(thing, (id, after.max(last)))?;
            if after > last {
                starts.put_ahead(&self.lives, (id, after));
            }
        }
        let address_without_a_row = self
            .lives
            .ids_at(last)
            .find(|id| !ids.contains(id))
            .and_then(|id| self.lives.life(id)?.addresses.at(last));
        match address_without_a_row {
            Some(address) => Err(RecordsDoNotFit::NoRowOf {
                address: address.clone(),
            }),
            None => Ok(Standing { starts }),
        }
    }

    fn fits_the_migrations(&self, held: &[MigrationOfTheRecords]) -> Result<(), RecordsDoNotFit> {
        for (place, held) in held.iter().enumerate() {
            let migration = held.name.clone();
            let in_the_folder = self.migrations.get(place).map(|entry| &entry.line);
            match in_the_folder {
                Some(line) if line.name == migration => {
                    if line.hash != held.hash {
                        return Err(RecordsDoNotFit::OtherText { migration });
                    }
                }
                Some(line) if self.moment_after(&migration).is_some() => {
                    return Err(RecordsDoNotFit::AfterAnother {
                        migration,
                        other: line.name.clone(),
                    });
                }
                Some(_) | None => return Err(RecordsDoNotFit::NotInTheFolder { migration }),
            }
        }
        Ok(())
    }

    fn moment_of(&self, thing: &ThingOfTheRecords, held: usize) -> Option<(usize, usize)> {
        let made = self.moment_after(&thing.origin.migration)?;
        let id = self.lives.id_made_at(&thing.origin.address, made)?;
        let after = self.moment_after(&thing.after)?;
        (made <= after && after <= held).then_some((id, after))
    }

    fn is_there_as_it_says(
        &self,
        thing: &ThingOfTheRecords,
        (id, moment): (usize, usize),
    ) -> Result<(), RecordsDoNotFit> {
        let address = thing.address.clone();
        let after = self.name_after(moment).unwrap_or_default().to_owned();
        match (thing.is_there, self.lives.is_there(id, moment)) {
            (true, false) => Err(RecordsDoNotFit::IsGone { address, after }),
            (false, true) => Err(RecordsDoNotFit::IsThere { address, after }),
            (true, true) | (false, false) => Ok(()),
        }
    }

    #[must_use]
    pub fn plan_from(&self, standing: &Standing) -> Plan {
        let to_carry_out = self
            .migrations
            .get(standing.starts.common()..)
            .unwrap_or_default();
        Plan {
            migrations: to_carry_out
                .iter()
                .map(|entry| entry.line.name.clone())
                .collect(),
            operations_one_by_one: to_carry_out
                .iter()
                .map(|entry| entry.count_of_the_operations)
                .sum(),
            steps: self
                .lives
                .foldings_from(&standing.starts)
                .iter()
                .map(|folding| self.step_of_a_plan(folding))
                .collect(),
        }
    }

    fn step_of_a_plan(&self, folding: &Folding) -> StepOfAPlan {
        let migrations = self.migrations.get(folding.starts.common()..folding.end);
        StepOfAPlan {
            migrations: migrations
                .unwrap_or_default()
                .iter()
                .map(|entry| entry.line.name.clone())
                .collect(),
            operations: folding
                .operations(&self.lives)
                .into_iter()
                .filter_map(|folded| self.operation_of_a_plan(folding, folded))
                .collect(),
        }
    }

    #[must_use]
    pub fn operation_on(
        &self,
        standing: &Standing,
        (thing, until): (&Origin, &str),
    ) -> Option<OperationOfAPlan> {
        let made = self.moment_after(&thing.migration)?;
        let id = self.lives.id_made_at(&thing.address, made)?;
        let folding = Folding {
            starts: standing.starts.clone(),
            end: self.moment_after(until)?,
        };
        self.operation_of_a_plan(&folding, folding.operation_on(&self.lives, id)?)
    }

    #[must_use]
    pub fn state_of(&self, thing: &Origin, after: &str) -> Option<StateOfAThing> {
        let made = self.moment_after(&thing.migration)?;
        let id = self.lives.id_made_at(&thing.address, made)?;
        let moment = self.moment_after(after)?;
        let life = self.lives.life(id)?;
        Some(StateOfAThing {
            address: life.addresses.at(moment)?.clone(),
            ty: life.ty.clone(),
            fields: self.fields_in(
                id,
                Step {
                    start: moment,
                    end: moment,
                },
            )?,
        })
    }

    fn fields_in(&self, id: usize, step: Step) -> Option<Vec<(String, FieldOfAPlan)>> {
        let values = self.lives.life(id)?.values_in(step);
        values
            .map(|(name, value)| Some((name.clone(), self.field_of_a_plan(value)?)))
            .collect()
    }

    fn origin_of(&self, id: usize) -> Option<Origin> {
        let moment = self.lives.moment_of_the_making_of(id)?;
        Some(Origin {
            migration: self.name_after(moment)?.to_owned(),
            address: self.lives.life(id)?.addresses.at(moment)?.clone(),
        })
    }

    fn operation_of_a_plan(
        &self,
        folding: &Folding,
        Folded { id, operation }: Folded,
    ) -> Option<OperationOfAPlan> {
        let life = self.lives.life(id)?;
        let step = folding.step_of(id);
        Some(OperationOfAPlan {
            thing: self.origin_of(id)?,
            address: life.address_in(step)?.clone(),
            ty: life.ty.clone(),
            fields: self.fields_in(id, step)?,
            operation,
        })
    }

    fn field_of_a_plan(&self, value: &Value) -> Option<FieldOfAPlan> {
        Some(match value {
            Value::Text(text) => FieldOfAPlan::Text(text.clone()),
            Value::Int(number) => FieldOfAPlan::Int(*number),
            Value::Bool(value) => FieldOfAPlan::Bool(*value),
            Value::Secret(name) => FieldOfAPlan::Secret(name.clone()),
            Value::Thing(id) => FieldOfAPlan::Thing(self.origin_of(*id)?),
        })
    }
}
