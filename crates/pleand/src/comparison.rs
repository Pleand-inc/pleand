use std::path::Path;

use pleand_migrations::{Difference, Folder, History, SNAPSHOT};
use pleand_state::Environment;
use pleand_syntax::printed;
use pleand_types::Provider;

use crate::fault::Fault;
use crate::migrations::{history_in, FolderOfMigrations};
use crate::project::{FOLDER_OF_MIGRATIONS, MAIN_FILE};
use crate::state::{state_of, State};
use crate::stop::Stop;

pub struct Comparison {
    pub files: usize,
    pub things: usize,
    pub folder: Folder,
    pub history: History,
    pub environments: Vec<Environment>,
    pub difference: Difference,
}

pub fn comparison_of(folder: &Path, providers: &[Provider]) -> Result<Comparison, Stop> {
    let State { files, project } = state_of(folder, providers)?;
    let folder = FolderOfMigrations::of(folder).read()?;
    let history = history_in(&folder)?;
    let things = project.things.len();
    let difference =
        Difference::between(history.things_after_the_last(), project.things, providers).map_err(
            |faults| {
                let printed = faults.iter().map(|fault| printed(fault, MAIN_FILE, &[]));
                Stop::Faults(printed.collect())
            },
        )?;
    Ok(Comparison {
        files,
        things,
        folder,
        history,
        environments: project.environments,
        difference,
    })
}

pub fn comparison_without_changes(
    folder: &Path,
    providers: &[Provider],
) -> Result<Comparison, Stop> {
    let comparison = comparison_of(folder, providers)?;
    if comparison.difference.is_empty() {
        return Ok(comparison);
    }
    let snapshot = format!("{FOLDER_OF_MIGRATIONS}/{SNAPSHOT}");
    Err(Stop::at(&snapshot, &Fault::ChangesInNoMigration))
}
