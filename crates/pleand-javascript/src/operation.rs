use std::collections::BTreeMap;

use pleand_migrations::{Change, Operation, OperationOfAPlan, ThingOfAMigration};
use pleand_state::Address;
use serde::Serialize;

use crate::value::{fields_of, value_of, Fields, Value};

#[derive(Serialize)]
pub struct Sides {
    before: Option<Value>,
    after: Option<Value>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Work {
    Create { fields: Fields },
    Update { changes: BTreeMap<String, Sides> },
    Delete { fields: Fields },
    Rename { from: String },
}

#[derive(Serialize)]
pub struct PlannedOperation {
    address: String,
    #[serde(rename = "type")]
    ty: String,
    sent: bool,
    #[serde(flatten)]
    work: Work,
}

fn changes_of(changes: &[Change]) -> BTreeMap<String, Sides> {
    changes
        .iter()
        .map(|change| {
            let sides = Sides {
                before: change.before.as_ref().map(value_of),
                after: change.after.as_ref().map(value_of),
            };
            (change.field.clone(), sides)
        })
        .collect()
}

fn address_and_work_of(operation: &Operation) -> (&Address, Work) {
    match operation {
        Operation::Rename { from, to } => {
            let from = from.to_string();
            (to, Work::Rename { from })
        }
        Operation::Create(ThingOfAMigration {
            address, fields, ..
        }) => {
            let fields = fields_of(fields);
            (address, Work::Create { fields })
        }
        Operation::Update { address, changes } => {
            let changes = changes_of(changes);
            (address, Work::Update { changes })
        }
        Operation::Delete(ThingOfAMigration {
            address, fields, ..
        }) => {
            let fields = fields_of(fields);
            (address, Work::Delete { fields })
        }
    }
}

pub fn planned(planned: &OperationOfAPlan) -> PlannedOperation {
    let (address, work) = address_and_work_of(&planned.operation);
    PlannedOperation {
        address: address.to_string(),
        ty: planned.ty.clone(),
        sent: planned.operation.is_sent(),
        work,
    }
}
