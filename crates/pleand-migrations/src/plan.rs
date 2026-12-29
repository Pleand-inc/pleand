use std::collections::HashSet;

use pleand_state::Address;

use crate::operation::Operation;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Origin {
    pub migration: String,
    pub address: Address,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldOfAPlan {
    Text(String),
    Int(i64),
    Bool(bool),
    Secret(String),
    Thing(Origin),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationOfAPlan {
    pub thing: Origin,
    pub address: Address,
    pub ty: String,
    pub fields: Vec<(String, FieldOfAPlan)>,
    pub operation: Operation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateOfAThing {
    pub address: Address,
    pub ty: String,
    pub fields: Vec<(String, FieldOfAPlan)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOfAPlan {
    pub migrations: Vec<String>,
    pub operations: Vec<OperationOfAPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub migrations: Vec<String>,
    pub operations_one_by_one: usize,
    pub steps: Vec<StepOfAPlan>,
}

impl OperationOfAPlan {
    fn is_a_rename(&self) -> bool {
        match self.operation {
            Operation::Rename { .. } => true,
            Operation::Create(_) | Operation::Update { .. } | Operation::Delete(_) => false,
        }
    }
}

impl StepOfAPlan {
    #[must_use]
    pub fn into_operations_by_thing(self) -> Vec<OperationOfAPlan> {
        let with_another: HashSet<Origin> = self
            .operations
            .iter()
            .filter(|planned| !planned.is_a_rename())
            .map(|planned| planned.thing.clone())
            .collect();
        let mut operations = self.operations;
        operations
            .retain(|planned| !planned.is_a_rename() || !with_another.contains(&planned.thing));
        operations
    }
}

impl Plan {
    pub fn operations(&self) -> impl Iterator<Item = &Operation> {
        self.steps
            .iter()
            .flat_map(|step| &step.operations)
            .map(|planned| &planned.operation)
    }
}
