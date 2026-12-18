use std::collections::BTreeMap;

use pleand_migrations::Origin;
use serde::Serialize;

use crate::rows::{MigrationRow, RequestRow, TargetRow, ThingRow};

#[derive(Debug, Default)]
pub(crate) enum NoteOfTheRequest {
    #[default]
    Stays,
    IsTakenOut,
    Is(RequestRow),
}

#[derive(Debug, Default)]
pub(crate) struct Write {
    pub(crate) has_ended: bool,
    pub(crate) targets: BTreeMap<String, TargetRow>,
    pub(crate) migrations: BTreeMap<usize, MigrationRow>,
    pub(crate) things: BTreeMap<Origin, ThingRow>,
    pub(crate) request: NoteOfTheRequest,
}

pub(crate) struct InJson {
    pub(crate) has_ended: bool,
    pub(crate) targets: String,
    pub(crate) migrations: String,
    pub(crate) things: String,
    pub(crate) takes_the_request_out: bool,
    pub(crate) request: String,
}

fn in_json(rows: &[impl Serialize]) -> serde_json::Result<String> {
    serde_json::to_string(rows)
}

impl Write {
    pub(crate) fn in_json(self) -> serde_json::Result<InJson> {
        let targets: Vec<TargetRow> = self.targets.into_values().collect();
        let migrations: Vec<MigrationRow> = self.migrations.into_values().collect();
        let things: Vec<ThingRow> = self.things.into_values().collect();
        let (takes_the_request_out, request) = match self.request {
            NoteOfTheRequest::Stays => (false, None),
            NoteOfTheRequest::IsTakenOut => (true, None),
            NoteOfTheRequest::Is(row) => (false, Some(row)),
        };
        Ok(InJson {
            has_ended: self.has_ended,
            targets: in_json(&targets)?,
            migrations: in_json(&migrations)?,
            things: in_json(&things)?,
            takes_the_request_out,
            request: in_json(request.as_slice())?,
        })
    }
}
