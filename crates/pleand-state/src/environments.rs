use pleand_evaluation::{Block, State};

use crate::fault::{Fault, Problem};
use crate::references::other_provider;
use crate::thing::provider_of;

const RECORDS: &str = "records";
const ON_DRIFT: &str = "on_drift";

fn is_a_target(block: &Block) -> bool {
    block.name != RECORDS && block.name != ON_DRIFT
}

fn incomplete(environment: &Block, targets: &[&Block]) -> Option<Fault> {
    let names = targets.iter().map(|target| target.name.as_str());
    let lacking: Vec<String> = std::iter::once(RECORDS)
        .chain(names)
        .filter(|name| !environment.entries.iter().any(|entry| entry.name == *name))
        .map(str::to_owned)
        .collect();
    (!lacking.is_empty()).then(|| Fault {
        file: environment.file.clone(),
        problem: Problem::EnvironmentLacks {
            environment: environment.name.clone(),
            names: lacking,
        },
        span: Some(environment.span),
    })
}

fn of_another_provider(
    state: &State,
    environment: &Block,
    target: &Block,
) -> Result<Option<Fault>, &'static str> {
    let entry = environment
        .entries
        .iter()
        .find(|entry| entry.name == target.name);
    let (Some(entry), Some(first)) = (entry, target.entries.first()) else {
        return Ok(None);
    };
    let provider = provider_of(&state.values, entry.value)?;
    let things = provider_of(&state.values, first.value)?;
    if provider == things || other_provider(&state.values, target)?.is_some() {
        return Ok(None);
    }
    Ok(Some(Fault {
        file: environment.file.clone(),
        problem: Problem::TargetOfAnotherProvider {
            target: target.name.clone(),
            provider: provider.to_owned(),
            things: things.to_owned(),
        },
        span: Some(entry.span_of_the_value),
    }))
}

pub(crate) fn faults_of(state: &State, project_file: &str) -> Result<Vec<Fault>, &'static str> {
    let (targets, others): (Vec<&Block>, Vec<&Block>) =
        state.blocks.iter().partition(|block| is_a_target(block));
    let mut faults: Vec<Fault> = others
        .into_iter()
        .map(|block| Fault {
            file: block.file.clone(),
            problem: Problem::NameOfNoTarget(block.name.clone()),
            span: Some(block.span),
        })
        .collect();
    if state.environments.is_empty() {
        faults.push(Fault::of_a_file(project_file, Problem::NoEnvironment));
    }
    for environment in &state.environments {
        faults.extend(incomplete(environment, &targets));
        for target in &targets {
            faults.extend(of_another_provider(state, environment, target)?);
        }
    }
    Ok(faults)
}
