use pleand_evaluation::{Block, NamedValue, State, Value, Values};

use crate::fault::{Fault, Problem};
use crate::held::{thing_of, Held};
use crate::references::other_provider;
use crate::thing::{provider_and_type, provider_of, FieldOfAThing};

const RECORDS: &str = "records";
const ON_DRIFT: &str = "on_drift";
const NO_RECORDS: &str = "an environment has no records";
const NO_ON_DRIFT: &str = "an environment does not say what it does with a change by hand";
const THING_IN_A_TARGET: &str = "a target holds a thing";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub provider: String,
    pub ty: String,
    pub fields: Vec<(String, FieldOfAThing)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnDrift {
    Fail,
    Revert,
    Ignore,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    pub name: String,
    pub variable_of_the_records: String,
    pub on_drift: OnDrift,
    pub targets: Vec<Target>,
}

fn names_a_target(name: &str) -> bool {
    name != RECORDS && name != ON_DRIFT
}

impl OnDrift {
    fn of(values: &Values, block: &Block) -> Option<Self> {
        let entry = block.entries.iter().find(|entry| entry.name == ON_DRIFT)?;
        let Value::Variant { variant, start } = entry.value else {
            return None;
        };
        match values.variant(variant, start).0 {
            "Fail" => Some(Self::Fail),
            "Revert" => Some(Self::Revert),
            "Ignore" => Some(Self::Ignore),
            _ => None,
        }
    }
}

impl Target {
    fn of(values: &Values, entry: &NamedValue) -> Result<Self, &'static str> {
        let stored = thing_of(entry.value)?;
        let (provider, ty) = provider_and_type(stored.type_in(values))?;
        let fields = stored.fields_in(values)?.into_iter().map(|(name, held)| {
            let field = match held {
                Held::Text(text) => FieldOfAThing::Text(values.text(text).to_owned()),
                Held::Int(number) => FieldOfAThing::Int(number),
                Held::Bool(value) => FieldOfAThing::Bool(value),
                Held::Secret(secret) => FieldOfAThing::Secret(values.text(secret).to_owned()),
                Held::Thing(_) => return Err(THING_IN_A_TARGET),
            };
            Ok((name.to_owned(), field))
        });
        Ok(Self {
            name: entry.name.clone(),
            provider: provider.to_owned(),
            ty: ty.to_owned(),
            fields: fields.collect::<Result<_, _>>()?,
        })
    }
}

impl Environment {
    fn of(values: &Values, block: &Block) -> Result<Self, &'static str> {
        let records = block.entries.iter().find_map(|entry| {
            if let Value::Records(variable) = entry.value {
                Some(values.text(variable).to_owned())
            } else {
                None
            }
        });
        Ok(Self {
            name: block.name.clone(),
            variable_of_the_records: records.ok_or(NO_RECORDS)?,
            on_drift: OnDrift::of(values, block).ok_or(NO_ON_DRIFT)?,
            targets: block
                .entries
                .iter()
                .filter(|entry| names_a_target(&entry.name))
                .map(|entry| Target::of(values, entry))
                .collect::<Result<_, _>>()?,
        })
    }
}

pub(crate) fn environments_of(state: &State) -> Result<Vec<Environment>, &'static str> {
    let blocks = state.environments.iter();
    blocks
        .map(|block| Environment::of(&state.values, block))
        .collect()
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
    let (targets, others): (Vec<&Block>, Vec<&Block>) = state
        .blocks
        .iter()
        .partition(|block| names_a_target(&block.name));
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
