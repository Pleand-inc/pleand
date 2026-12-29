mod comparison;
mod fault;
mod next_migration;
mod paths;
mod placement;
mod plan;
mod providers;
mod state;
mod written;

use pleand_migrations::Answers;
use pleand_state::Thing;

pub use comparison::Comparison;
pub use fault::Fault;
pub use next_migration::{MissingAnswers, NewMigration, NextMigration};
pub use paths::{
    is_a_file_of_the_state, is_a_folder_of_the_state, Texts, FOLDER_OF_MIGRATIONS, PROJECT_FILE,
};
pub use plan::{plan_after, PlanAfterAMigration};
pub use state::state_in;
pub use written::{address_of, NameOfAMigration, NotOfItsForm};

use crate::fault::Problem;

fn comparison_in(texts: &Texts) -> Result<Comparison, Vec<Fault>> {
    if !texts.contains_key(PROJECT_FILE) {
        return Err(vec![Fault::of_a_file(
            PROJECT_FILE,
            &Problem::NoProjectFile,
        )]);
    }
    let state = state_in(texts, Vec::new())?;
    Comparison::of(state, texts)
}

pub fn things_in(texts: &Texts) -> Result<Vec<Thing>, Vec<Fault>> {
    Ok(comparison_in(texts)?.things().to_vec())
}

pub fn next_migration_in(
    texts: &Texts,
    name: Option<&NameOfAMigration>,
    answers: &Answers,
) -> Result<NextMigration, Vec<Fault>> {
    Ok(comparison_in(texts)?.next_migration(name, answers))
}

pub fn plan_in(texts: &Texts, after: Option<&str>) -> Result<PlanAfterAMigration, Vec<Fault>> {
    let past = comparison_in(texts)?.past_without_changes()?;
    Ok(plan_after(&past, after))
}
