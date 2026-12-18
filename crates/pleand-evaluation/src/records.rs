use std::collections::HashMap;

use pleand_names::Meaning;
use pleand_syntax::{Record, Span};

use crate::compiler::Compiler;
use crate::instruction::Instruction;
use crate::machine::{Machine, Stop};
use crate::program::{Plan, Source};
use crate::values::{Read, RecordType, Slice, Value, SOME};

impl Compiler {
    pub(crate) fn record(&mut self, record: &Record, span: Span) {
        for field in &record.fields {
            self.expression(&field.value);
        }
        if let Some(base) = &record.base {
            self.expression(base);
        }
        let written = record.fields.len();
        let takes = written + usize::from(record.base.is_some());
        let key = match self.meaning(record.ty.span.start) {
            Some(Meaning::Item { file, name }) => Some((file, name)),
            Some(Meaning::TypeOfAProvider { provider, name }) => Some((provider, name)),
            Some(
                Meaning::BuiltIn(_)
                | Meaning::Variant { .. }
                | Meaning::Parameter { .. }
                | Meaning::Line { .. }
                | Meaning::NameOfAPattern { .. },
            )
            | None => None,
        };
        let Some(ty) = key.and_then(|key| self.types.get(&key).copied()) else {
            self.emit(Instruction::Impossible("a record has no type"), span);
            return;
        };
        let start = self.program.sources.len();
        if let Some(found) = self.program.values.types.get(ty) {
            self.program.sources.extend(Self::sources(found, record));
        }
        let fields = Slice {
            start,
            length: self.program.sources.len() - start,
        };
        self.program.plans.push(Plan {
            ty,
            written,
            fields,
        });
        let plan = self.program.plans.len() - 1;
        self.emit(Instruction::Record { plan, takes }, span);
    }

    fn sources(ty: &RecordType, record: &Record) -> Vec<Source> {
        let written: HashMap<&str, usize> = record
            .fields
            .iter()
            .enumerate()
            .map(|(place, field)| (field.name.text.as_str(), place))
            .collect();
        ty.fields
            .iter()
            .enumerate()
            .map(|(place, name)| match written.get(name.as_str()) {
                Some(found) => Source::Written(*found),
                None if record.base.is_some() => Source::Base(place),
                None => Source::Absent(ty.left_out),
            })
            .collect()
    }
}

impl Machine {
    pub(crate) fn make_record(&mut self, plan: usize, takes: usize) -> Result<Value, Stop> {
        let plan = self
            .program
            .plans
            .get(plan)
            .copied()
            .ok_or(Stop::mistake("a record has no plan"))?;
        self.will_hold(plan.fields.length)?;
        let first = self
            .stack
            .len()
            .checked_sub(takes)
            .ok_or(Stop::mistake("a record has too few values"))?;
        let base = match self.stack.get(first + plan.written) {
            Some(Value::Record { start, .. }) => *start,
            Some(_) | None => 0,
        };
        let start = self.values.cells.len();
        for place in 0..plan.fields.length {
            let source = self
                .program
                .sources
                .get(plan.fields.start + place)
                .copied()
                .ok_or(Stop::mistake("a field has no source"))?;
            let value = match source {
                Source::Written(place) => self
                    .stack
                    .get(first + place)
                    .copied()
                    .ok_or(Stop::mistake("a field has no value"))?,
                Source::Base(place) => self.cell(base + place)?,
                Source::Absent(value) => value,
            };
            self.values.cells.push(value);
        }
        self.stack.truncate(first);
        Ok(Value::Record { ty: plan.ty, start })
    }

    pub(crate) fn field(&mut self, name: usize) -> Result<Value, Stop> {
        let record = self.pop()?;
        let Value::Record { ty, start } = record else {
            return Err(Stop::mistake("a field is read of a value that has none"));
        };
        let read = self
            .values
            .types
            .get(ty)
            .and_then(|found| found.reads.get(&name))
            .copied()
            .ok_or(Stop::mistake("a record has no such field"))?;
        match read {
            Read::Written(place) => self.cell(start + place),
            Read::MayBeLeftOut(place) => {
                let value = self.cell(start + place)?;
                if value == Value::LeftOut {
                    return Ok(Value::NONE);
                }
                self.will_hold(1)?;
                Ok(Value::Variant {
                    variant: SOME,
                    start: self.values.add(&[value]).start,
                })
            }
            Read::Later(field) => {
                self.will_hold(1)?;
                Ok(Value::Later {
                    thing: self.values.add(&[record]).start,
                    field,
                })
            }
        }
    }
}
