use pleand_evaluation::{Block, State};

use crate::fault::{Fault, Problem};
use crate::references::first_of_a_second_provider;
use crate::thing::provider_of;

const RECORDS: &str = "records";
const ON_DRIFT: &str = "on_drift";

fn is_a_target(block: &Block) -> bool {
    block.name != RECORDS && block.name != ON_DRIFT
}

fn lacking(environment: &Block, targets: &[&Block]) -> Vec<String> {
    let names = targets.iter().map(|target| target.name.as_str());
    std::iter::once(RECORDS)
        .chain(names)
        .filter(|name| !environment.entries.iter().any(|entry| entry.name == *name))
        .map(str::to_owned)
        .collect()
}

fn of_another_provider(state: &State, environment: &Block, target: &Block) -> Option<Fault> {
    if first_of_a_second_provider(&state.values, target).is_some() {
        return None;
    }
    let things = provider_of(&state.values, target.entries.first()?.value);
    let entry = environment
        .entries
        .iter()
        .find(|entry| entry.name == target.name)?;
    let provider = provider_of(&state.values, entry.value);
    (provider != things).then(|| Fault {
        file: environment.file.clone(),
        problem: Problem::TargetOfAnotherProvider {
            target: target.name.clone(),
            provider,
            things,
        },
        span: Some(entry.span_of_the_value),
    })
}

pub(crate) fn faults_of(state: &State, project_file: &str) -> Vec<Fault> {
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
        let lacking = lacking(environment, &targets);
        if !lacking.is_empty() {
            faults.push(Fault {
                file: environment.file.clone(),
                problem: Problem::EnvironmentLacks {
                    environment: environment.name.clone(),
                    names: lacking,
                },
                span: Some(environment.span),
            });
        }
        faults.extend(
            targets
                .iter()
                .filter_map(|target| of_another_provider(state, environment, target)),
        );
    }
    faults
}
