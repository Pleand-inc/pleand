use std::collections::{BTreeMap, BTreeSet};

use pleand_state::{Environment, Target};

use crate::failure::{DifferenceOfATarget, RefusedRecords};
use crate::rows::{FieldOfATarget, TargetRow};

fn shown(field: &FieldOfATarget) -> String {
    match field {
        FieldOfATarget::Int(number) => number.to_string(),
        FieldOfATarget::Bool(value) => value.to_string(),
        FieldOfATarget::Text(text) => text.clone(),
        FieldOfATarget::Secret { secret } => format!("secret({secret})"),
    }
}

fn is_the_same(held: Option<&FieldOfATarget>, named: Option<&FieldOfATarget>) -> bool {
    match (held, named) {
        (Some(FieldOfATarget::Secret { .. }), Some(FieldOfATarget::Secret { .. })) => true,
        (held, named) => held == named,
    }
}

pub(crate) fn row_of(target: &Target) -> TargetRow {
    TargetRow {
        name: target.name.clone(),
        provider: target.provider.clone(),
        ty: target.ty.clone(),
        fields: target
            .fields
            .iter()
            .filter_map(|(name, field)| Some((name.clone(), FieldOfATarget::of(field)?)))
            .collect(),
    }
}

pub(crate) fn rows_of(environment: &Environment) -> BTreeMap<String, TargetRow> {
    let rows = environment.targets.iter().map(row_of);
    rows.map(|row| (row.name.clone(), row)).collect()
}

fn difference(held: &TargetRow, named: &TargetRow) -> Option<DifferenceOfATarget> {
    if held.provider != named.provider {
        return Some(DifferenceOfATarget::Provider {
            held: held.provider.clone(),
            named: named.provider.clone(),
        });
    }
    if held.ty != named.ty {
        return Some(DifferenceOfATarget::Type {
            held: held.ty.clone(),
            named: named.ty.clone(),
        });
    }
    let fields: BTreeSet<&String> = held.fields.keys().chain(named.fields.keys()).collect();
    fields.into_iter().find_map(|field| {
        let (held, named) = (held.fields.get(field), named.fields.get(field));
        (!is_the_same(held, named)).then(|| DifferenceOfATarget::Field {
            field: field.clone(),
            held: held.map(shown),
            named: named.map(shown),
        })
    })
}

pub(crate) fn first_other_account(
    held: &[TargetRow],
    named: &BTreeMap<String, TargetRow>,
) -> Option<RefusedRecords> {
    held.iter().find_map(|held| {
        Some(RefusedRecords::OfAnotherTarget {
            target: held.name.clone(),
            difference: difference(held, named.get(&held.name)?)?,
        })
    })
}
