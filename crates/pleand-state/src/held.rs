use pleand_evaluation::{Slice, Value, Values};

const NO_THING: &str = "an entry of a `manage` block holds no thing";
const NO_FIELD: &str = "a field of a thing holds a value that no thing takes";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct StoredThing {
    ty: usize,
    start: usize,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Held {
    Text(Slice),
    Int(i64),
    Bool(bool),
    Secret(Slice),
    Thing(StoredThing),
}

impl Held {
    fn of(value: Value) -> Option<Self> {
        match value {
            Value::Text(text) => Some(Self::Text(text)),
            Value::Int(number) => Some(Self::Int(number)),
            Value::Bool(value) => Some(Self::Bool(value)),
            Value::Secret(name) => Some(Self::Secret(name)),
            Value::Record { ty, start } => Some(Self::Thing(StoredThing { ty, start })),
            Value::Decimal(_)
            | Value::List(_)
            | Value::Tuple(_)
            | Value::Variant { .. }
            | Value::Function { .. }
            | Value::Records(_)
            | Value::Later { .. }
            | Value::LeftOut => None,
        }
    }

    pub(crate) fn thing(self) -> Option<StoredThing> {
        match self {
            Self::Thing(thing) => Some(thing),
            Self::Text(_) | Self::Int(_) | Self::Bool(_) | Self::Secret(_) => None,
        }
    }
}

pub(crate) fn thing_of(value: Value) -> Result<StoredThing, &'static str> {
    Held::of(value).and_then(Held::thing).ok_or(NO_THING)
}

impl StoredThing {
    pub(crate) fn type_in(self, values: &Values) -> &str {
        values.record(self.ty, self.start).0
    }

    pub(crate) fn fields_in(self, values: &Values) -> Result<Vec<(&str, Held)>, &'static str> {
        let (_, fields) = values.record(self.ty, self.start);
        fields
            .into_iter()
            .map(|(name, value)| Ok((name, Held::of(value).ok_or(NO_FIELD)?)))
            .collect()
    }
}
