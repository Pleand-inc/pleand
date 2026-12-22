use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use pleand_evaluation::{Block, NamedValue, Value, Values};

use crate::fault::{Fault, Problem};
use crate::held::{thing_of, Held};
use crate::numbers::Numbers;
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

pub(crate) fn other_provider(
    values: &Values,
    block: &Block,
) -> Result<Option<Fault>, &'static str> {
    let mut first = None;
    for entry in &block.entries {
        let provider = provider_of(values, entry.value)?;
        let first = *first.get_or_insert(provider);
        if provider != first {
            return Ok(Some(Fault {
                file: block.file.clone(),
                problem: Problem::SecondProvider {
                    address: address(block, entry),
                    provider: provider.to_owned(),
                    first: first.to_owned(),
                },
                span: Some(entry.span),
            }));
        }
    }
    Ok(None)
}

impl References {
    pub(crate) fn of(values: Values, blocks: &[Block]) -> Result<Self, &'static str> {
        let things = blocks
            .iter()
            .flat_map(|block| &block.entries)
            .map(|entry| thing_of(entry.value))
            .collect::<Result<_, _>>()?;
        let numbers = Numbers::of_the_things(&values, things)?;
        Ok(Self { values, numbers })
    }

    fn number(&self, value: Value) -> Result<usize, &'static str> {
        self.numbers.of(thing_of(value)?)
    }

    pub(crate) fn in_a_block(
        &self,
        block: &Block,
    ) -> Result<(Vec<Thing>, Vec<Fault>), &'static str> {
        let mut faults = Vec::from_iter(other_provider(&self.values, block)?);
        let mut entry_of = HashMap::new();
        let mut told = HashSet::new();
        for entry in &block.entries {
            let first: &NamedValue = match entry_of.entry(self.number(entry.value)?) {
                Entry::Vacant(place) => {
                    place.insert(entry);
                    continue;
                }
                Entry::Occupied(found) => found.get(),
            };
            if told.insert(entry.span_of_the_value.start) {
                faults.push(Fault {
                    file: block.file.clone(),
                    problem: Problem::EqualEntries {
                        later: address(block, entry),
                        first: address(block, first),
                    },
                    span: Some(entry.span_of_the_value),
                });
            }
        }
        let mut missing = HashSet::new();
        let mut things = Vec::new();
        for entry in &block.entries {
            let stored = thing_of(entry.value)?;
            let mut fields = Vec::new();
            for (name, held) in stored.fields_in(&self.values)? {
                let field = match held {
                    Held::Text(text) => FieldOfAThing::Text(self.values.text(text).to_owned()),
                    Held::Int(number) => FieldOfAThing::Int(number),
                    Held::Bool(value) => FieldOfAThing::Bool(value),
                    Held::Secret(secret) => {
                        FieldOfAThing::Secret(self.values.text(secret).to_owned())
                    }
                    Held::Thing(thing) => {
                        let number = self.numbers.of(thing)?;
                        if let Some(found) = entry_of.get(&number) {
                            FieldOfAThing::Reference(address(block, found))
                        } else {
                            if missing.insert(number) {
                                faults.push(Fault {
                                    file: block.file.clone(),
                                    problem: Problem::NoEntry {
                                        address: address(block, entry),
                                        field: name.to_owned(),
                                        thing: thing_in_short(&self.values, thing)?,
                                    },
                                    span: Some(entry.span),
                                });
                            }
                            continue;
                        }
                    }
                };
                fields.push((name.to_owned(), field));
            }
            let (provider, ty) = provider_and_type(stored.type_in(&self.values))?;
            things.push(Thing {
                address: address(block, entry),
                provider: provider.to_owned(),
                ty: ty.to_owned(),
                fields,
            });
        }
        Ok((things, faults))
    }
}
