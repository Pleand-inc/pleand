use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use pleand_state::{Address, Thing};
use pleand_syntax::{Placed, Span};

use crate::difference::Difference;
use crate::misfit::Misfit;
use crate::operation::Migration;
use crate::snapshot::{things_in, written_snapshot, SNAPSHOT};
use crate::sum::{written_sum, Line, Sum, SUM};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

impl MigrationFile {
    pub const ENDING: &'static str = ".migration";

    pub(crate) fn path(name: &str) -> String {
        format!("{name}{}", Self::ENDING)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Folder {
    pub migrations: Vec<MigrationFile>,
    pub snapshot: Option<Vec<u8>>,
    pub sum: Option<Vec<u8>>,
}

impl Folder {
    #[must_use]
    pub fn bytes_of(&self, file: &str) -> &[u8] {
        let name = file.strip_suffix(MigrationFile::ENDING);
        let migration = self
            .migrations
            .iter()
            .find(|migration| Some(migration.name.as_str()) == name);
        match migration {
            Some(migration) => &migration.bytes,
            None => self.snapshot.as_deref().unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaultOfTheFolder {
    pub file: String,
    pub problem: Problem,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Missing,
    NotInTheSum,
    NotAsItWasWritten,
    Text(pleand_syntax::Fault),
    OtherName { named: String, span: Span },
    AfterAnother { before: String, span: Span },
    DoesNotFit { misfit: Box<Misfit>, span: Span },
    NotWhatTheMigrationsGive { address: Address },
    StateAfterAnotherMigration { named: String, span: Span },
    AddressTwice { address: Address, span: Span },
    ReferenceToNothing { address: Address, span: Span },
}

const WHAT_A_PERSON_DOES: &str = "Give the folder `migrations` the files that git has, take out of it the files that git does not have, and run `pleand generate` again";

impl fmt::Display for FaultOfTheFolder {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.problem {
            Problem::Missing => write!(
                formatter,
                "the file is missing, and the other files of the folder need it. {WHAT_A_PERSON_DOES}"
            ),
            Problem::NotInTheSum => write!(
                formatter,
                "`{SUM}` does not name this migration. {WHAT_A_PERSON_DOES}"
            ),
            Problem::NotAsItWasWritten => write!(
                formatter,
                "the file is not as `pleand generate` wrote it. {WHAT_A_PERSON_DOES}"
            ),
            Problem::Text(fault) => write!(formatter, "{fault}"),
            Problem::OtherName { named, .. } => {
                write!(formatter, "`{named}` is not the name of this file")
            }
            Problem::AfterAnother { before, .. } => write!(
                formatter,
                "the migration before this one in the folder is `{before}`"
            ),
            Problem::DoesNotFit { misfit, .. } => write!(
                formatter,
                "the operation does not fit the ones before it: {misfit}"
            ),
            Problem::NotWhatTheMigrationsGive { address } => write!(
                formatter,
                "the migrations give another state at `{address}`"
            ),
            Problem::StateAfterAnotherMigration { named, .. } => {
                write!(formatter, "`{named}` is not the last migration")
            }
            Problem::AddressTwice { address, .. } => {
                write!(formatter, "the file holds `{address}` twice")
            }
            Problem::ReferenceToNothing { address, .. } => {
                write!(formatter, "the file holds nothing at `{address}`")
            }
        }
    }
}

impl Placed for FaultOfTheFolder {
    fn span(&self) -> Option<Span> {
        match &self.problem {
            Problem::Missing
            | Problem::NotInTheSum
            | Problem::NotAsItWasWritten
            | Problem::NotWhatTheMigrationsGive { .. } => None,
            Problem::Text(fault) => fault.span(),
            Problem::OtherName { span, .. }
            | Problem::AfterAnother { span, .. }
            | Problem::DoesNotFit { span, .. }
            | Problem::StateAfterAnotherMigration { span, .. }
            | Problem::AddressTwice { span, .. }
            | Problem::ReferenceToNothing { span, .. } => Some(*span),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Name {
    number: Option<u64>,
    text: String,
}

impl Name {
    fn of(text: &str) -> Self {
        let digits = text.split_once('_').map_or("", |(digits, _)| digits);
        let number = digits.chars().try_fold(0_u64, |number, digit| {
            number
                .checked_mul(10)?
                .checked_add(u64::from(digit.to_digit(10)?))
        });
        Self {
            number: number.filter(|_| !digits.is_empty()),
            text: text.to_owned(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct History {
    migrations: Vec<Line>,
    things: Vec<Thing>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFile {
    pub name: String,
    pub text: String,
}

fn fault(file: &str, problem: Problem) -> FaultOfTheFolder {
    FaultOfTheFolder {
        file: file.to_owned(),
        problem,
    }
}

fn migrations_that_fit(
    files: &[MigrationFile],
    sum: &[Line],
) -> Result<Vec<Line>, FaultOfTheFolder> {
    let in_the_folder: BTreeMap<Name, &[u8]> = files
        .iter()
        .map(|file| (Name::of(&file.name), file.bytes.as_slice()))
        .collect();
    let in_the_sum: BTreeMap<Name, &Line> = sum
        .iter()
        .map(|line| (Name::of(&line.name), line))
        .collect();
    let names: BTreeSet<&Name> = in_the_folder.keys().chain(in_the_sum.keys()).collect();
    let mut lines: Vec<Line> = Vec::new();
    for name in names {
        let path = MigrationFile::path(&name.text);
        let Some(bytes) = in_the_folder.get(name) else {
            return Err(fault(&path, Problem::Missing));
        };
        let Some(written) = in_the_sum.get(name) else {
            return Err(fault(&path, Problem::NotInTheSum));
        };
        let line = Line::after(lines.last(), &name.text, bytes);
        if line != **written {
            return Err(fault(&path, Problem::NotAsItWasWritten));
        }
        lines.push(line);
    }
    Ok(lines)
}

impl History {
    pub fn of(folder: &Folder) -> Result<Self, FaultOfTheFolder> {
        if *folder == Folder::default() {
            return Ok(Self::default());
        }
        let Some(bytes_of_the_sum) = &folder.sum else {
            return Err(fault(SUM, Problem::Missing));
        };
        let Some(sum) = Sum::read(bytes_of_the_sum) else {
            return Err(fault(SUM, Problem::NotAsItWasWritten));
        };
        let migrations = migrations_that_fit(&folder.migrations, &sum.migrations)?;
        let Some(snapshot) = &folder.snapshot else {
            return Err(fault(SNAPSHOT, Problem::Missing));
        };
        if Line::after(migrations.last(), SNAPSHOT, snapshot) != sum.snapshot {
            return Err(fault(SNAPSHOT, Problem::NotAsItWasWritten));
        }
        if written_sum(&migrations, &sum.snapshot) != sum.text {
            return Err(fault(SUM, Problem::NotAsItWasWritten));
        }
        let last = migrations.last().map(|line| line.name.as_str());
        let things = things_in(snapshot, last).map_err(|problem| fault(SNAPSHOT, problem))?;
        Ok(Self { migrations, things })
    }

    #[must_use]
    pub fn count_of_the_migrations(&self) -> usize {
        self.migrations.len()
    }

    pub(crate) fn names_of_the_migrations(&self) -> impl Iterator<Item = &str> {
        self.migrations.iter().map(|line| line.name.as_str())
    }

    pub(crate) fn things(&self) -> &[Thing] {
        &self.things
    }

    #[must_use]
    pub fn things_after_the_last(&self) -> Vec<Thing> {
        self.things.clone()
    }

    #[must_use]
    pub fn name_of_the_next(&self, name: &str) -> String {
        let greatest = self
            .migrations
            .iter()
            .filter_map(|line| Name::of(&line.name).number)
            .max()
            .unwrap_or(0);
        format!("{:04}_{name}", greatest.saturating_add(1))
    }

    #[must_use]
    pub fn files_with(&self, migration: &Migration, difference: &Difference) -> [NewFile; 3] {
        let last = self.migrations.last();
        let text = migration.written_after(last.map(|line| line.name.as_str()));
        let snapshot = written_snapshot(&migration.name, difference.things_after());
        let mut migrations = self.migrations.clone();
        migrations.push(Line::after(last, &migration.name, text.as_bytes()));
        let of_the_snapshot = Line::after(migrations.last(), SNAPSHOT, snapshot.as_bytes());
        [
            NewFile {
                name: MigrationFile::path(&migration.name),
                text,
            },
            NewFile {
                name: SNAPSHOT.to_owned(),
                text: snapshot,
            },
            NewFile {
                name: SUM.to_owned(),
                text: written_sum(&migrations, &of_the_snapshot),
            },
        ]
    }
}
