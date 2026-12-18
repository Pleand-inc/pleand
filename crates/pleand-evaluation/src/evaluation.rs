use std::collections::HashSet;
use std::mem;

use pleand_syntax::{is_the_name_of_a_value, written_text, Span};

use crate::fault::{Fault, Problem};
use crate::machine::{Limits, Machine, Stop};
use crate::program::{BlockOfEntries, EntryOfABlock, Place, Program, Step};
use crate::values::{Slice, Value, Values, BYTES_OF_A_VALUE};

const ON_DRIFT: &str = "on_drift";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedValue {
    pub name: String,
    pub span: Span,
    pub span_of_the_value: Span,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub file: String,
    pub name: String,
    pub span: Span,
    pub entries: Vec<NamedValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueOfALet {
    pub file: String,
    pub name: String,
    pub value: Value,
}

#[derive(Debug, Clone, Default)]
pub struct State {
    pub values: Values,
    pub lets: Vec<ValueOfALet>,
    pub blocks: Vec<Block>,
    pub environments: Vec<Block>,
}

struct FaultOfAnItem {
    place: Place,
    item: Place,
    reached_from: Option<String>,
    problem: Problem,
}

struct Evaluation {
    machine: Machine,
    faults: Vec<FaultOfAnItem>,
    ended: bool,
}

struct NamesOfABlock {
    block: String,
    given: HashSet<String>,
}

impl NamesOfABlock {
    fn give(&mut self, name: &str) -> Result<(), Problem> {
        if self.given.insert(name.to_owned()) {
            return Ok(());
        }
        Err(Problem::NameGivenTwice {
            name: name.to_owned(),
            block: self.block.clone(),
        })
    }
}

impl Evaluation {
    fn add_fault(&mut self, item: usize, found: (Place, Problem)) {
        let (place, problem) = found;
        self.ended |= matches!(problem, Problem::MoreSteps(_) | Problem::MoreValues(_));
        let Some(item) = self.machine.program.items.get(item) else {
            return;
        };
        self.faults.push(FaultOfAnItem {
            place,
            item: item.place,
            reached_from: (!item.place.holds(place)).then(|| item.name.clone()),
            problem,
        });
    }

    fn value_of(&mut self, item: usize) -> Option<Value> {
        if self.ended {
            return None;
        }
        match self.machine.value_of_an_item(item) {
            Ok(value) => Some(value),
            Err(stop) => {
                self.stopped(item, stop);
                None
            }
        }
    }

    fn stopped(&mut self, item: usize, stop: Stop) {
        let innermost = self.machine.leave_every_call().unwrap_or(item);
        let Stop::Fault(problem) = stop else {
            return;
        };
        let place = self.machine.program.places.get(self.machine.current);
        if let Some(place) = place.copied() {
            self.add_fault(innermost, (place, problem));
        }
    }

    fn block(&mut self, block: &BlockOfEntries) -> Block {
        let mut names = NamesOfABlock {
            block: block.name.clone(),
            given: HashSet::new(),
        };
        let mut entries = Vec::new();
        for entry in &block.entries {
            match entry {
                EntryOfABlock::Named {
                    name,
                    place,
                    place_of_the_value,
                    item,
                } => {
                    let given = names.give(name);
                    let value = self.value_of(*item);
                    match (value, given) {
                        (None, _) => {}
                        (Some(value), Ok(())) => entries.push(NamedValue {
                            name: name.clone(),
                            span: place.span(),
                            span_of_the_value: place_of_the_value.span(),
                            value,
                        }),
                        (Some(_), Err(problem)) => self.add_fault(*item, (*place, problem)),
                    }
                }
                EntryOfABlock::Spread { place, item } => {
                    let Some(value) = self.value_of(*item) else {
                        continue;
                    };
                    match self.pairs(value, &mut names) {
                        Ok(pairs) => {
                            entries.extend(pairs.into_iter().map(|(name, value)| NamedValue {
                                name,
                                span: place.span(),
                                span_of_the_value: place.span(),
                                value,
                            }));
                        }
                        Err(Stop::Fault(problem)) => self.add_fault(*item, (*place, problem)),
                        Err(Stop::Followed) => {}
                    }
                }
            }
        }
        let files = &self.machine.program.files;
        Block {
            file: files.get(block.place.file).cloned().unwrap_or_default(),
            name: block.name.clone(),
            span: block.place.span(),
            entries,
        }
    }

    fn pairs(
        &mut self,
        value: Value,
        names: &mut NamesOfABlock,
    ) -> Result<Vec<(String, Value)>, Stop> {
        let Value::List(list) = value else {
            return Err(Stop::mistake("`..` stands before a value that is no list"));
        };
        let mut pairs = Vec::new();
        for place in 0..list.length {
            let (name, value) = self.pair(list.start + place)?;
            self.machine.count(1 + name.length / BYTES_OF_A_VALUE)?;
            let name = self.machine.values.text(name);
            if !is_the_name_of_a_value(name) {
                return Err(Stop::Fault(Problem::NoNameOfAnEntry(written_text(name))));
            }
            names.give(name).map_err(Stop::Fault)?;
            pairs.push((name.to_owned(), value));
        }
        Ok(pairs)
    }

    fn pair(&self, place: usize) -> Result<(Slice, Value), Stop> {
        let Value::Tuple(parts) = self.machine.cell(place)? else {
            return Err(Stop::mistake("`..` gives a value that is no pair"));
        };
        let Value::Text(name) = self.machine.cell(parts.start)? else {
            return Err(Stop::mistake("a pair after `..` has no name"));
        };
        Ok((name, self.machine.cell(parts.start + 1)?))
    }

    fn environment(&mut self, block: &BlockOfEntries) -> Block {
        let mut found = self.block(block);
        if !found.entries.iter().any(|entry| entry.name == ON_DRIFT) {
            found.entries.push(NamedValue {
                name: ON_DRIFT.to_owned(),
                span: found.span,
                span_of_the_value: found.span,
                value: Value::FAIL,
            });
        }
        found
    }

    fn faults(self) -> Vec<Fault> {
        let files = self.machine.program.files;
        let mut faults = self.faults;
        faults.sort_by_key(|fault| (fault.place, fault.item));
        faults.dedup_by_key(|fault| fault.place);
        faults
            .into_iter()
            .map(|fault| Fault {
                file: files.get(fault.place.file).cloned().unwrap_or_default(),
                problem: fault.problem,
                span: fault.place.span(),
                reached_from: fault.reached_from,
            })
            .collect()
    }
}

impl Program {
    pub fn evaluated(mut self, limits: Limits) -> Result<State, Vec<Fault>> {
        let steps = mem::take(&mut self.steps);
        let mut evaluation = Evaluation {
            machine: Machine::new(self, limits),
            faults: Vec::new(),
            ended: false,
        };
        let mut state = State::default();
        for (file, step) in &steps {
            match step {
                Step::Let { name, item } => {
                    let value = evaluation.value_of(*item);
                    let file = evaluation.machine.program.files.get(*file);
                    state.lets.extend(value.map(|value| ValueOfALet {
                        file: file.cloned().unwrap_or_default(),
                        name: name.clone(),
                        value,
                    }));
                }
                Step::Manage(block) => state.blocks.push(evaluation.block(block)),
                Step::Environment(block) => {
                    state.environments.push(evaluation.environment(block));
                }
            }
            if evaluation.ended {
                break;
            }
        }
        if evaluation.faults.is_empty() {
            state.values = evaluation.machine.values;
            return Ok(state);
        }
        Err(evaluation.faults())
    }
}
