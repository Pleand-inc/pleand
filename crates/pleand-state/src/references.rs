use std::collections::{HashMap, HashSet};

use pleand_evaluation::{Block, NamedValue, Value, Values};

use crate::fault::{Fault, Problem};
use crate::numbers::{Numbers, NO_FIELD, NO_THING};
use crate::thing::{provider_and_type, provider_of, thing_in_short, Address, FieldOfAThing, Thing};

pub(crate) struct References {
    values: Values,
    numbers: Numbers,
}

fn address(block: &Block, entry: &NamedValue) -> Address {
    Address {
        target: block.name.clone(),
        name: entry.name.clone(),
    }
}

pub(crate) fn first_of_a_second_provider(values: &Values, block: &Block) -> Option<usize> {
    let first = provider_of(values, block.entries.first()?.value);
    block
        .entries
        .iter()
        .position(|entry| provider_of(values, entry.value) != first)
}

impl References {
    pub(crate) fn of(values: Values, blocks: &[Block]) -> Result<Self, &'static str> {
        let things = blocks
            .iter()
            .flat_map(|block| block.entries.iter().map(|entry| entry.value))
            .collect();
        let numbers = Numbers::of(&values, things)?;
        Ok(Self { values, numbers })
    }

    fn number(&self, value: Value) -> Option<usize> {
        let Value::Record { ty, start } = value else {
            return None;
        };
        self.numbers.of_a_thing(ty, start)
    }

    pub(crate) fn in_a_block(
        &self,
        block: &Block,
    ) -> Result<(Vec<Thing>, Vec<Fault>), &'static str> {
        let mut faults = self.equal_entries(block);
        faults.extend(self.second_provider(block));
        let mut first = HashMap::new();
        for entry in &block.entries {
            let number = self.number(entry.value).ok_or(NO_THING)?;
            first.entry(number).or_insert(entry);
        }
        let mut missing = HashSet::new();
        let mut things = Vec::new();
        for entry in &block.entries {
            let Value::Record { ty, start } = entry.value else {
                return Err(NO_THING);
            };
            let (name, written) = self.values.record(ty, start);
            let mut fields = Vec::new();
            for (field, value) in written {
                if let Some(plain) = self.plain(value) {
                    fields.push((field.to_owned(), plain));
                    continue;
                }
                let number = self.number(value).ok_or(NO_FIELD)?;
                if let Some(found) = first.get(&number) {
                    let reference = FieldOfAThing::Reference(address(block, found));
                    fields.push((field.to_owned(), reference));
                } else if missing.insert(number) {
                    faults.push(Fault {
                        file: block.file.clone(),
                        problem: Problem::NoEntry {
                            address: address(block, entry),
                            field: field.to_owned(),
                            thing: self.in_short(value),
                        },
                        span: Some(entry.span),
                    });
                }
            }
            let (provider, ty) = provider_and_type(name);
            things.push(Thing {
                address: address(block, entry),
                provider: provider.to_owned(),
                ty: ty.to_owned(),
                fields,
            });
        }
        Ok((things, faults))
    }

    fn plain(&self, value: Value) -> Option<FieldOfAThing> {
        match value {
            Value::Text(text) => Some(FieldOfAThing::Text(self.values.text(text).to_owned())),
            Value::Int(number) => Some(FieldOfAThing::Int(number)),
            Value::Secret(name) => Some(FieldOfAThing::Secret(self.values.text(name).to_owned())),
            Value::Record { .. }
            | Value::Decimal(_)
            | Value::Bool(_)
            | Value::List(_)
            | Value::Tuple(_)
            | Value::Variant { .. }
            | Value::Function { .. }
            | Value::Records(_)
            | Value::Later { .. }
            | Value::LeftOut => None,
        }
    }

    fn in_short(&self, value: Value) -> String {
        let Value::Record { ty, start } = value else {
            return String::new();
        };
        thing_in_short(&self.values, ty, start)
    }

    fn equal_entries(&self, block: &Block) -> Vec<Fault> {
        let mut first = HashMap::new();
        let mut told = HashSet::new();
        let mut faults = Vec::new();
        for entry in &block.entries {
            let number = self.number(entry.value);
            let earlier: &NamedValue = first.entry(number).or_insert(entry);
            let span = entry.span_of_the_value;
            if earlier.name == entry.name || !told.insert((span.start, span.end)) {
                continue;
            }
            faults.push(Fault {
                file: block.file.clone(),
                problem: Problem::EqualEntries {
                    later: address(block, entry),
                    first: address(block, earlier),
                },
                span: Some(span),
            });
        }
        faults
    }

    fn second_provider(&self, block: &Block) -> Option<Fault> {
        let place = first_of_a_second_provider(&self.values, block)?;
        let entry = block.entries.get(place)?;
        let first = block.entries.first()?;
        Some(Fault {
            file: block.file.clone(),
            problem: Problem::SecondProvider {
                address: address(block, entry),
                provider: provider_of(&self.values, entry.value),
                first: provider_of(&self.values, first.value),
            },
            span: Some(entry.span),
        })
    }
}
