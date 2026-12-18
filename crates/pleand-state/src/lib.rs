mod environments;
mod fault;
mod held;
mod numbers;
mod references;
mod thing;

use pleand_evaluation::State;

pub use fault::{Fault, Problem};
pub use thing::{Address, FieldOfAThing, Thing};

use crate::references::References;

fn things_and_faults(
    state: State,
    project_file: &str,
) -> Result<(Vec<Thing>, Vec<Fault>), &'static str> {
    let mut faults = environments::faults_of(&state, project_file)?;
    let mut things = Vec::new();
    let references = References::of(state.values, &state.blocks)?;
    for block in &state.blocks {
        let (of_the_block, of_its_faults) = references.in_a_block(block)?;
        things.extend(of_the_block);
        faults.extend(of_its_faults);
    }
    Ok((things, faults))
}

pub fn things_of(state: State, project_file: &str) -> Result<Vec<Thing>, Vec<Fault>> {
    let (things, mut faults) = things_and_faults(state, project_file).map_err(|mistake| {
        vec![Fault::of_a_file(
            project_file,
            Problem::MistakeOfPleand(mistake),
        )]
    })?;
    if faults.is_empty() {
        return Ok(things);
    }
    faults.sort_by(|one, other| one.place().cmp(&other.place()));
    Err(faults)
}
