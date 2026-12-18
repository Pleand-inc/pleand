use std::collections::HashMap;
use std::hash::Hash;

use pleand_evaluation::{Value, Values};

pub(crate) const NO_THING: &str = "an entry of a `manage` block holds no thing";
pub(crate) const NO_FIELD: &str = "a field of a thing holds a value that no thing takes";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    Text(usize),
    Int(i64),
    Secret(usize),
    Thing(usize),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Numbers {
    of_a_place: HashMap<(usize, usize), usize>,
}

fn number<T: Eq + Hash>(numbers: &mut HashMap<T, usize>, of: T) -> usize {
    let next = numbers.len();
    *numbers.entry(of).or_insert(next)
}

impl Numbers {
    pub(crate) fn of(values: &Values, things: Vec<Value>) -> Result<Self, &'static str> {
        let mut numbers = Self::default();
        let mut texts = HashMap::new();
        let mut contents = HashMap::new();
        let mut waiting = things;
        while let Some(thing) = waiting.last().copied() {
            let Value::Record { ty, start } = thing else {
                return Err(NO_THING);
            };
            if numbers.of_a_thing(ty, start).is_some() {
                waiting.pop();
                continue;
            }
            let (_, fields) = values.record(ty, start);
            let before = waiting.len();
            waiting.extend(
                fields
                    .iter()
                    .map(|(_, value)| *value)
                    .filter(|value| numbers.lacks(*value)),
            );
            if waiting.len() > before {
                continue;
            }
            let content = fields
                .into_iter()
                .map(|(name, value)| {
                    let part = match value {
                        Value::Text(text) => Part::Text(number(&mut texts, values.text(text))),
                        Value::Secret(name) => Part::Secret(number(&mut texts, values.text(name))),
                        Value::Int(number) => Part::Int(number),
                        Value::Record { ty, start } => {
                            Part::Thing(numbers.of_a_thing(ty, start).ok_or(NO_FIELD)?)
                        }
                        Value::Decimal(_)
                        | Value::Bool(_)
                        | Value::List(_)
                        | Value::Tuple(_)
                        | Value::Variant { .. }
                        | Value::Function { .. }
                        | Value::Records(_)
                        | Value::Later { .. }
                        | Value::LeftOut => return Err(NO_FIELD),
                    };
                    Ok((name, part))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let found = number(&mut contents, (ty, content));
            numbers.of_a_place.insert((ty, start), found);
            waiting.pop();
        }
        Ok(numbers)
    }

    pub(crate) fn of_a_thing(&self, ty: usize, start: usize) -> Option<usize> {
        self.of_a_place.get(&(ty, start)).copied()
    }

    fn lacks(&self, value: Value) -> bool {
        matches!(value, Value::Record { ty, start } if self.of_a_thing(ty, start).is_none())
    }
}
