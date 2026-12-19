mod environments;
mod fault;
mod held;
mod numbers;
mod references;
mod thing;

use pleand_evaluation::State;

pub use environments::{Environment, OnDrift, Target};
pub use fault::{Fault, Problem};
pub use thing::{Address, FieldOfAThing, Thing};

use crate::references::References;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub things: Vec<Thing>,
    pub environments: Vec<Environment>,
}

fn project_and_faults(
    state: State,
    project_file: &str,
) -> Result<(Project, Vec<Fault>), &'static str> {
    let mut faults = environments::faults_of(&state, project_file)?;
    let environments = if faults.is_empty() {
        environments::environments_of(&state)?
    } else {
        Vec::new()
    };
    let mut things = Vec::new();
    let references = References::of(state.values, &state.blocks)?;
    for block in &state.blocks {
        let (of_the_block, of_its_faults) = references.in_a_block(block)?;
        things.extend(of_the_block);
        faults.extend(of_its_faults);
    }
    let project = Project {
        things,
        environments,
    };
    Ok((project, faults))
}

pub fn project_of(state: State, project_file: &str) -> Result<Project, Vec<Fault>> {
    let (project, mut faults) = project_and_faults(state, project_file).map_err(|mistake| {
        vec![Fault::of_a_file(
            project_file,
            Problem::MistakeOfPleand(mistake),
        )]
    })?;
    if faults.is_empty() {
        return Ok(project);
    }
    faults.sort_by(|one, other| one.place().cmp(&other.place()));
    Err(faults)
}
