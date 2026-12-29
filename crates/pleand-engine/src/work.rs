use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::mem;

use pleand_migrations::{Operation, OperationOfAPlan, Origin, StateOfAThing};

use crate::rows::{MigrationRow, TargetRow};
use crate::write::Write;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Deed {
    NoRequest,
    Create,
    Update(BTreeSet<String>),
    Delete,
}

#[derive(Debug, Clone)]
pub(crate) struct Work {
    pub(crate) thing: Origin,
    pub(crate) after: String,
    pub(crate) state: StateOfAThing,
    pub(crate) deed: Deed,
}

#[derive(Default)]
pub(crate) struct Step {
    pub(crate) migrations: BTreeMap<usize, MigrationRow>,
    pub(crate) targets: BTreeMap<String, TargetRow>,
    pub(crate) works: VecDeque<Work>,
    pub(crate) has_begun: bool,
}

impl Deed {
    fn of(operation: Operation) -> Self {
        match operation {
            Operation::Create(_) => Self::Create,
            Operation::Delete(_) => Self::Delete,
            Operation::Rename { .. } => Self::NoRequest,
            Operation::Update { changes, .. } => {
                let sent: BTreeSet<String> = changes
                    .into_iter()
                    .filter(|change| change.after.is_some())
                    .map(|change| change.field)
                    .collect();
                if sent.is_empty() {
                    Self::NoRequest
                } else {
                    Self::Update(sent)
                }
            }
        }
    }
}

impl Work {
    pub(crate) fn of(planned: OperationOfAPlan, after: &str) -> Self {
        Self {
            thing: planned.thing,
            after: after.to_owned(),
            state: StateOfAThing {
                address: planned.address,
                ty: planned.ty,
                fields: planned.fields,
            },
            deed: Deed::of(planned.operation),
        }
    }

    pub(crate) fn writes_back_too(&mut self, drifted: &mut BTreeMap<Origin, BTreeSet<String>>) {
        let Deed::Update(sent) = &mut self.deed else {
            return;
        };
        let names = drifted.remove(&self.thing).unwrap_or_default();
        let managed = self.state.fields.iter().map(|(name, _)| name);
        sent.extend(managed.filter(|name| names.contains(*name)).cloned());
    }
}

impl Step {
    pub(crate) fn begins(&mut self, write: &mut Write) {
        if !self.has_begun {
            self.has_begun = true;
            write.migrations.extend(self.migrations.clone());
            write.targets.append(&mut self.targets);
        }
    }

    pub(crate) fn ends(&mut self, write: &mut Write) {
        let migrations = mem::take(&mut self.migrations).into_iter();
        let carried_out = migrations.map(|(place, migration)| (place, migration.carried_out()));
        write.migrations.extend(carried_out);
        write.targets.append(&mut self.targets);
    }
}
