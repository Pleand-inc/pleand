use std::path::Path;

use pleand_migrations::Past;
use pleand_project::{state_in, Comparison, Texts};

use crate::migrations::add_the_migrations;
use crate::project::files_of;
use crate::stop::Stop;

pub struct ComparisonOfAFolder {
    pub files: usize,
    pub comparison: Comparison,
    texts: Texts,
}

impl ComparisonOfAFolder {
    pub fn read(folder: &Path) -> Result<Self, Stop> {
        let (mut texts, not_read) = files_of(folder).map_err(Stop::NoProject)?;
        let files = texts.len();
        let state = state_in(&texts, not_read).map_err(|faults| Stop::at_each(&faults, &texts))?;
        add_the_migrations(&mut texts, folder)?;
        let comparison =
            Comparison::of(state, &texts).map_err(|faults| Stop::at_each(&faults, &texts))?;
        Ok(Self {
            files,
            comparison,
            texts,
        })
    }

    pub fn without_changes(&self) -> Result<&Comparison, Stop> {
        self.comparison
            .without_changes()
            .map_err(|faults| Stop::at_each(&faults, &self.texts))
    }

    pub fn past_without_changes(&self) -> Result<Past, Stop> {
        self.comparison
            .past_without_changes()
            .map_err(|faults| Stop::at_each(&faults, &self.texts))
    }
}
