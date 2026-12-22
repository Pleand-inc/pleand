use std::collections::BTreeMap;

use js_sys::JSON;
use pleand_migrations::{Answers, Plan, RefusedRename, Rename};
use pleand_project::{
    next_migration_in, plan_in, things_in, Fault, MissingAnswers, NameOfAMigration, NewMigration,
    NextMigration, PlanAfterAMigration, Texts,
};
use pleand_state::Thing;
use pleand_syntax::{line_and_column_of, LineAndColumn};
use serde::Serialize;
use wasm_bindgen::JsValue;

use crate::mistake::Mistake;
use crate::operation::{planned, PlannedOperation};
use crate::value::{fields_of, Fields};

#[derive(Serialize)]
pub struct Place {
    line: usize,
    column: usize,
}

#[derive(Serialize)]
pub struct FaultOfAFile {
    file: String,
    place: Option<Place>,
    message: String,
}

#[derive(Serialize)]
pub struct ManagedThing {
    provider: String,
    #[serde(rename = "type")]
    ty: String,
    fields: Fields,
}

#[derive(Serialize)]
pub struct Pair {
    from: String,
    to: String,
}

#[derive(Serialize)]
pub struct RefusedPair {
    #[serde(flatten)]
    pair: Pair,
    message: String,
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Answer {
    Faults {
        faults: Vec<FaultOfAFile>,
    },
    Things {
        things: BTreeMap<String, ManagedThing>,
    },
    Migration {
        name: String,
        files: BTreeMap<String, String>,
    },
    Nothing,
    Questions {
        needs_a_name: bool,
        renames: Vec<Pair>,
        deletions: Vec<String>,
    },
    Refused {
        renames: Vec<RefusedPair>,
    },
    Plan {
        migrations: Vec<String>,
        operations_one_by_one: usize,
        operations: Vec<PlannedOperation>,
    },
    UnknownMigration {
        last: Option<String>,
    },
}

fn pair_of(rename: &Rename) -> Pair {
    Pair {
        from: rename.from.to_string(),
        to: rename.to.to_string(),
    }
}

fn place_of(fault: &Fault, texts: &Texts) -> Option<Place> {
    let LineAndColumn { line, column } = line_and_column_of(fault, texts.get(&fault.file)?)?;
    Some(Place { line, column })
}

fn managed(thing: Thing) -> (String, ManagedThing) {
    let managed = ManagedThing {
        provider: thing.provider,
        ty: thing.ty,
        fields: fields_of(&thing.fields),
    };
    (thing.address.to_string(), managed)
}

fn refused(refused: &RefusedRename) -> RefusedPair {
    RefusedPair {
        pair: pair_of(&refused.rename),
        message: refused.to_string(),
    }
}

impl Answer {
    fn of_the_faults(faults: Vec<Fault>, texts: &Texts) -> Self {
        let faults = faults
            .into_iter()
            .map(|fault| FaultOfAFile {
                place: place_of(&fault, texts),
                file: fault.file,
                message: fault.message,
            })
            .collect();
        Self::Faults { faults }
    }

    fn of_the_next_migration(next: NextMigration) -> Self {
        match next {
            NextMigration::Refused(renames) => Self::Refused {
                renames: renames.iter().map(refused).collect(),
            },
            NextMigration::NothingDiffers => Self::Nothing,
            NextMigration::AnswersMissing(MissingAnswers {
                needs_a_name,
                questions,
            }) => Self::Questions {
                needs_a_name,
                renames: questions.renames.iter().map(pair_of).collect(),
                deletions: questions
                    .deletions
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            },
            NextMigration::Written(NewMigration { migration, files }) => Self::Migration {
                name: migration.name,
                files: files
                    .into_iter()
                    .map(|file| (file.name, file.text))
                    .collect(),
            },
        }
    }

    fn of_the_plan(plan: Plan) -> Self {
        Self::Plan {
            migrations: plan.migrations,
            operations_one_by_one: plan.operations_one_by_one,
            operations: plan
                .steps
                .iter()
                .flat_map(|step| &step.operations)
                .map(planned)
                .collect(),
        }
    }

    pub fn with_the_things(texts: &Texts) -> Self {
        match things_in(texts) {
            Ok(things) => Self::Things {
                things: things.into_iter().map(managed).collect(),
            },
            Err(faults) => Self::of_the_faults(faults, texts),
        }
    }

    pub fn with_the_next_migration(
        texts: &Texts,
        name: Option<&NameOfAMigration>,
        answers: &Answers,
    ) -> Self {
        match next_migration_in(texts, name, answers) {
            Ok(next) => Self::of_the_next_migration(next),
            Err(faults) => Self::of_the_faults(faults, texts),
        }
    }

    pub fn with_the_plan(texts: &Texts, last: Option<&str>) -> Self {
        match plan_in(texts, last) {
            Ok(PlanAfterAMigration::Plan(plan)) => Self::of_the_plan(plan),
            Ok(PlanAfterAMigration::NoSuchMigration { last }) => Self::UnknownMigration { last },
            Err(faults) => Self::of_the_faults(faults, texts),
        }
    }

    pub fn as_an_object(&self) -> Result<JsValue, Mistake> {
        let json = serde_json::to_string(self).map_err(Mistake::NotWritten)?;
        JSON::parse(&json).map_err(Mistake::Thrown)
    }
}
