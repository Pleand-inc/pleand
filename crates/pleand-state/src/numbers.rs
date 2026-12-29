use std::collections::HashMap;
use std::hash::Hash;

use pleand_evaluation::Values;

use crate::held::{Held, StoredThing};

const NO_NUMBER: &str = "a thing was not numbered";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    Text(usize),
    Int(i64),
    Bool(bool),
    Secret(usize),
    Thing(usize),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Numbers {
    given: HashMap<StoredThing, usize>,
}

fn number<T: Eq + Hash>(numbers: &mut HashMap<T, usize>, of: T) -> usize {
    let next = numbers.len();
    *numbers.entry(of).or_insert(next)
}

impl Numbers {
    pub(crate) fn of_the_things(
        values: &Values,
        things: Vec<StoredThing>,
    ) -> Result<Self, &'static str> {
        let mut numbers = Self::default();
        let mut texts = HashMap::new();
        let mut contents = HashMap::new();
        let mut waiting = things;
        while let Some(thing) = waiting.last().copied() {
            if numbers.given.contains_key(&thing) {
                waiting.pop();
                continue;
            }
            let fields = thing.fields_in(values)?;
            let before = waiting.len();
            waiting.extend(
                fields
                    .iter()
                    .filter_map(|(_, held)| held.thing())
                    .filter(|thing| !numbers.given.contains_key(thing)),
            );
            if waiting.len() > before {
                continue;
            }
            let content = fields
                .into_iter()
                .map(|(name, held)| {
                    let part = match held {
                        Held::Text(text) => Part::Text(number(&mut texts, values.text(text))),
                        Held::Int(number) => Part::Int(number),
                        Held::Bool(value) => Part::Bool(value),
                        Held::Secret(name) => Part::Secret(number(&mut texts, values.text(name))),
                        Held::Thing(thing) => Part::Thing(numbers.of(thing)?),
                    };
                    Ok((name, part))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let found = number(&mut contents, (thing.type_in(values), content));
            numbers.given.insert(thing, found);
        }
        Ok(numbers)
    }

    pub(crate) fn of(&self, thing: StoredThing) -> Result<usize, &'static str> {
        self.given.get(&thing).copied().ok_or(NO_NUMBER)
    }
}
