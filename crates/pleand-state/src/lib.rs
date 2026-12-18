mod environments;
mod fault;
mod numbers;
mod references;
mod thing;

use pleand_evaluation::State;

pub use fault::{Fault, Problem};
pub use thing::{Address, FieldOfAThing, Thing};

use crate::references::References;

pub fn things_of(state: State, project_file: &str) -> Result<Vec<Thing>, Vec<Fault>> {
    let mut faults = environments::faults_of(&state, project_file);
    let mut things = Vec::new();
    let found = References::of(state.values, &state.blocks).and_then(|references| {
        state.blocks.iter().try_for_each(|block| {
            let (of_the_block, of_its_faults) = references.in_a_block(block)?;
            things.extend(of_the_block);
            faults.extend(of_its_faults);
            Ok(())
        })
    });
    if let Err(mistake) = found {
        faults.push(Fault::of_a_file(
            project_file,
            Problem::MistakeOfPleand(mistake),
        ));
    }
    if faults.is_empty() {
        return Ok(things);
    }
    faults.sort_by(|one, other| one.place().cmp(&other.place()));
    Err(faults)
}
