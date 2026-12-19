use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::reading::{Found, ThingRead};
use crate::request::{Body, Request};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FieldThatWasThere {
    pub(crate) field: String,
    pub(crate) value: Found,
    pub(crate) is_secret: bool,
    pub(crate) is_of_the_tool: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct ThingThatWasThere {
    field: (),
    value: Box<RawValue>,
    is_secret: bool,
    is_of_the_tool: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub(crate) enum WhatWasThere {
    Fields(Vec<FieldThatWasThere>),
    Whole([ThingThatWasThere; 1]),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Kept {
    #[default]
    Nothing,
    Fields(BTreeSet<String>),
    Whole,
}

pub(crate) enum WhatBecameOfAChange {
    IsCarriedOut,
    IsNot(Kept),
}

impl FieldThatWasThere {
    pub(crate) fn secret(field: &str) -> Self {
        Self {
            field: field.to_owned(),
            value: Found::Empty,
            is_secret: true,
            is_of_the_tool: None,
        }
    }

    fn is_replaced_by(&self, request: &Request) -> bool {
        sent(request, &self.field).is_some_and(|sent| sent != self.value)
    }
}

fn sent(request: &Request, field: &str) -> Option<Found> {
    match &request.body {
        Body::Update { fields, .. } => {
            let (_, value) = fields.iter().find(|(name, _)| name == field)?;
            Found::of(value)
        }
        Body::Create { .. } | Body::Delete { .. } => None,
    }
}

fn names(fields: Vec<&FieldThatWasThere>) -> Kept {
    Kept::Fields(fields.into_iter().map(|was| was.field.clone()).collect())
}

impl WhatWasThere {
    pub(crate) fn nothing() -> Self {
        Self::Fields(Vec::new())
    }

    pub(crate) fn whole(value: Box<RawValue>, is_of_the_tool: bool) -> Self {
        Self::Whole([ThingThatWasThere {
            field: (),
            value,
            is_secret: false,
            is_of_the_tool,
        }])
    }

    pub(crate) fn written_over_by(&self, request: &Request) -> Kept {
        match (&request.body, self) {
            (Body::Delete { .. }, _) | (_, Self::Whole(_)) => Kept::Whole,
            (Body::Create { .. } | Body::Update { .. }, Self::Fields(fields)) => names(
                fields
                    .iter()
                    .filter(|was| was.is_secret || was.is_replaced_by(request))
                    .collect(),
            ),
        }
    }

    pub(crate) fn fields_to_look_at(&self) -> BTreeSet<String> {
        match self {
            Self::Fields(fields) => fields
                .iter()
                .filter(|was| !was.is_secret)
                .map(|was| was.field.clone())
                .collect(),
            Self::Whole(_) => BTreeSet::new(),
        }
    }

    pub(crate) fn what_became_of(
        &self,
        change: &Request,
        read: Option<&ThingRead>,
    ) -> WhatBecameOfAChange {
        let fields = match self {
            Self::Fields(fields) => fields,
            Self::Whole(_) => return WhatBecameOfAChange::IsNot(Kept::Nothing),
        };
        let now = |was: &FieldThatWasThere| read.and_then(|read| read.fields.get(&was.field));
        let replaced = fields.iter().filter(|was| was.is_replaced_by(change));
        let (still_there, written_over): (Vec<_>, Vec<_>) =
            replaced.partition(|was| now(was) == Some(&was.value));
        let has_one_that_was_sent = written_over
            .iter()
            .any(|was| now(was).is_some_and(|now| Some(now) == sent(change, &was.field).as_ref()));
        if still_there.is_empty() && has_one_that_was_sent {
            WhatBecameOfAChange::IsCarriedOut
        } else {
            WhatBecameOfAChange::IsNot(names(written_over))
        }
    }
}
