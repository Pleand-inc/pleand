use std::path::Path;

use pleand_migrations::{Difference, History};
use pleand_syntax::printed;
use pleand_types::Provider;

use crate::migrations::FolderOfMigrations;
use crate::project::MAIN_FILE;
use crate::state::state_of;
use crate::stop::Stop;

pub struct Comparison {
    pub files: usize,
    pub things: usize,
    pub history: History,
    pub difference: Difference,
}

pub fn comparison_of(folder: &Path, providers: &[Provider]) -> Result<Comparison, Stop> {
    let state = state_of(folder, providers)?;
    let history = FolderOfMigrations::of(folder).history()?;
    let things = state.things.len();
    let difference = Difference::between(history.things_after_the_last(), state.things, providers)
        .map_err(|faults| {
            let printed = faults.iter().map(|fault| printed(fault, MAIN_FILE, &[]));
            Stop::Faults(printed.collect())
        })?;
    Ok(Comparison {
        files: state.files,
        things,
        history,
        difference,
    })
}
