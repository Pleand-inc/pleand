use std::collections::HashMap;

use pleand_names::BuiltInVariant;

use crate::decimal::Decimal;

pub(crate) const BYTES_OF_A_VALUE: usize = 32;

pub(crate) const SOME: usize = 0;
pub(crate) const NONE: usize = 1;
pub(crate) const FAIL: usize = 2;
pub(crate) const REVERT: usize = 3;
pub(crate) const IGNORE: usize = 4;

pub(crate) const BUILT_IN_VARIANTS: [(BuiltInVariant, usize); 5] = [
    (BuiltInVariant::Some, 1),
    (BuiltInVariant::None, 0),
    (BuiltInVariant::Fail, 0),
    (BuiltInVariant::Revert, 0),
    (BuiltInVariant::Ignore, 0),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slice {
    pub(crate) start: usize,
    pub(crate) length: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Decimal(Decimal),
    Bool(bool),
    Text(Slice),
    List(Slice),
    Tuple(Slice),
    Variant { variant: usize, start: usize },
    Record { ty: usize, start: usize },
    Function { function: usize, start: usize },
    Secret(Slice),
    Records(Slice),
    Later { thing: usize, field: usize },
    LeftOut,
}

impl Value {
    pub(crate) const NONE: Self = Self::Variant {
        variant: NONE,
        start: 0,
    };

    pub(crate) const FAIL: Self = Self::Variant {
        variant: FAIL,
        start: 0,
    };
}

#[derive(Debug, Clone)]
pub(crate) struct Variant {
    pub(crate) name: String,
    pub(crate) values: usize,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Read {
    Written(usize),
    MayBeLeftOut(usize),
    Later(usize),
}

#[derive(Debug, Clone)]
pub(crate) struct RecordType {
    pub(crate) name: String,
    pub(crate) left_out: Value,
    pub(crate) fields: Vec<String>,
    pub(crate) assigned: Vec<String>,
    pub(crate) reads: HashMap<usize, Read>,
}

#[derive(Debug, Clone, Default)]
pub struct Values {
    pub(crate) cells: Vec<Value>,
    pub(crate) text: String,
    pub(crate) held_by_texts: usize,
    pub(crate) variants: Vec<Variant>,
    pub(crate) types: Vec<RecordType>,
}

pub(crate) fn held_by_a_text(bytes: usize) -> usize {
    1 + bytes / BYTES_OF_A_VALUE
}

impl Values {
    pub(crate) fn held(&self) -> usize {
        self.cells.len() + self.held_by_texts
    }

    #[must_use]
    pub fn text(&self, text: Slice) -> &str {
        self.text
            .get(text.start..text.start + text.length)
            .unwrap_or_default()
    }

    #[must_use]
    pub fn parts(&self, parts: Slice) -> &[Value] {
        self.cells
            .get(parts.start..parts.start + parts.length)
            .unwrap_or_default()
    }

    pub(crate) fn values_of_a_variant(&self, variant: usize, start: usize) -> Slice {
        Slice {
            start,
            length: self.variants.get(variant).map_or(0, |found| found.values),
        }
    }

    pub(crate) fn fields_of_a_record(&self, ty: usize, start: usize) -> Slice {
        Slice {
            start,
            length: self.types.get(ty).map_or(0, |found| found.fields.len()),
        }
    }

    #[must_use]
    pub fn variant(&self, variant: usize, start: usize) -> (&str, &[Value]) {
        let name = self
            .variants
            .get(variant)
            .map_or("", |found| found.name.as_str());
        (name, self.parts(self.values_of_a_variant(variant, start)))
    }

    #[must_use]
    pub fn record(&self, ty: usize, start: usize) -> (&str, Vec<(&str, Value)>) {
        let Some(found) = self.types.get(ty) else {
            return ("", Vec::new());
        };
        let written = found
            .fields
            .iter()
            .zip(self.parts(self.fields_of_a_record(ty, start)))
            .filter(|(_, value)| **value != Value::LeftOut)
            .map(|(name, value)| (name.as_str(), *value))
            .collect();
        (&found.name, written)
    }

    #[must_use]
    pub fn later(&self, thing: usize, field: usize) -> (Value, &str) {
        let thing = self.cells.get(thing).copied().unwrap_or(Value::LeftOut);
        let Value::Record { ty, .. } = thing else {
            return (thing, "");
        };
        let name = self
            .types
            .get(ty)
            .and_then(|found| found.assigned.get(field))
            .map_or("", String::as_str);
        (thing, name)
    }

    pub(crate) fn add_text(&mut self, text: &str) -> Slice {
        let start = self.text.len();
        self.text.push_str(text);
        self.held_by_texts += held_by_a_text(text.len());
        Slice {
            start,
            length: text.len(),
        }
    }

    pub(crate) fn add(&mut self, parts: &[Value]) -> Slice {
        let start = self.cells.len();
        self.cells.extend_from_slice(parts);
        Slice {
            start,
            length: parts.len(),
        }
    }
}
