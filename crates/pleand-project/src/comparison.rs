use pleand_migrations::{
    Answers, Difference, FaultOfTheFolder, Folder, History, Migration, NewFile, Open, Past,
    Questions, SNAPSHOT,
};
use pleand_state::{Environment, Project, Thing};

use crate::fault::{Fault, Problem};
use crate::next_migration::{MissingAnswers, NewMigration, NextMigration};
use crate::paths::{migrations_in, path_in_the_migrations, Texts, MAIN_FILE};
use crate::providers::providers;
use crate::written::NameOfAMigration;

pub struct Comparison {
    pub environments: Vec<Environment>,
    folder: Folder,
    history: History,
    difference: Difference,
}

fn in_the_migrations(fault: &FaultOfTheFolder) -> Vec<Fault> {
    vec![Fault::of(&path_in_the_migrations(&fault.file), fault)]
}

impl Comparison {
    pub fn of(state: Project, texts: &Texts) -> Result<Self, Vec<Fault>> {
        let folder = migrations_in(texts);
        let history = History::of(&folder).map_err(|fault| in_the_migrations(&fault))?;
        let before = history.things_after_the_last();
        let difference =
            Difference::between(before, state.things, &providers()).map_err(|faults| {
                faults
                    .iter()
                    .map(|fault| Fault::of(MAIN_FILE, fault))
                    .collect::<Vec<_>>()
            })?;
        Ok(Self {
            environments: state.environments,
            folder,
            history,
            difference,
        })
    }

    #[must_use]
    pub fn things(&self) -> &[Thing] {
        self.difference.things_after()
    }

    #[must_use]
    pub fn count_of_the_migrations(&self) -> usize {
        self.history.count_of_the_migrations()
    }

    pub fn without_changes(&self) -> Result<&Self, Vec<Fault>> {
        if self.difference.is_empty() {
            return Ok(self);
        }
        Err(vec![Fault::of_a_file(
            &path_in_the_migrations(SNAPSHOT),
            &Problem::ChangesInNoMigration,
        )])
    }

    pub fn past_without_changes(&self) -> Result<Past, Vec<Fault>> {
        self.without_changes()?;
        Past::of(&self.folder, &self.history).map_err(|fault| in_the_migrations(&fault))
    }

    fn written(&self, migration: Migration) -> NewMigration {
        let files = self
            .history
            .files_with(&migration, &self.difference)
            .map(|file| NewFile {
                name: path_in_the_migrations(&file.name),
                text: file.text,
            });
        NewMigration { migration, files }
    }

    #[must_use]
    pub fn next_migration(
        &self,
        name: Option<&NameOfAMigration>,
        answers: &Answers,
    ) -> NextMigration {
        let needs_a_name = name.is_none();
        match (self.difference.operations(answers), name) {
            (Err(Open::Refused(renames)), _) => NextMigration::Refused(renames),
            (Err(Open::Questions(questions)), _) => NextMigration::AnswersMissing(MissingAnswers {
                needs_a_name,
                questions,
            }),
            (Ok(operations), _) if operations.is_empty() => NextMigration::NothingDiffers,
            (Ok(_), None) => NextMigration::AnswersMissing(MissingAnswers {
                needs_a_name,
                questions: Questions::default(),
            }),
            (Ok(operations), Some(name)) => NextMigration::Written(self.written(Migration {
                name: self.history.name_of_the_next(name.text()),
                operations,
            })),
        }
    }
}
