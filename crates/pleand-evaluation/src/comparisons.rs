use std::cmp::Ordering;

use crate::instruction::Comparison;
use crate::machine::{Machine, Stop};
use crate::values::{Slice, Value, BYTES_OF_A_VALUE};

enum Looked {
    Same,
    Different,
    AtTheirParts(Slice, Slice),
}

impl Looked {
    fn of(same: bool) -> Self {
        if same {
            Self::Same
        } else {
            Self::Different
        }
    }
}

fn split(parts: Slice) -> Option<(usize, Slice)> {
    let length = parts.length.checked_sub(1)?;
    Some((
        parts.start,
        Slice {
            start: parts.start + 1,
            length,
        },
    ))
}

impl Machine {
    fn look(&mut self, one: Value, other: Value) -> Result<Looked, Stop> {
        self.count(1)?;
        if one == other {
            return Ok(Looked::Same);
        }
        match (one, other) {
            (Value::Int(_), Value::Int(_))
            | (Value::Decimal(_), Value::Decimal(_))
            | (Value::Bool(_), Value::Bool(_))
            | (Value::LeftOut, _)
            | (_, Value::LeftOut) => Ok(Looked::Different),
            (Value::Text(one), Value::Text(other)) => {
                if one.length != other.length {
                    return Ok(Looked::Different);
                }
                self.count(one.length / BYTES_OF_A_VALUE)?;
                Ok(Looked::of(self.values.text(one) == self.values.text(other)))
            }
            (Value::List(one), Value::List(other)) | (Value::Tuple(one), Value::Tuple(other)) => {
                if one.length != other.length {
                    return Ok(Looked::Different);
                }
                Ok(Looked::AtTheirParts(one, other))
            }
            (
                Value::Variant { variant, start },
                Value::Variant {
                    variant: other,
                    start: start_of_the_other,
                },
            ) => {
                if variant != other {
                    return Ok(Looked::Different);
                }
                Ok(Looked::AtTheirParts(
                    self.values.values_of_a_variant(variant, start),
                    self.values.values_of_a_variant(other, start_of_the_other),
                ))
            }
            (
                Value::Record { ty, start },
                Value::Record {
                    ty: other,
                    start: start_of_the_other,
                },
            ) => Ok(Looked::AtTheirParts(
                self.values.fields_of_a_record(ty, start),
                self.values.fields_of_a_record(other, start_of_the_other),
            )),
            _ => Err(Stop::mistake("two values of other types are compared")),
        }
    }

    pub(crate) fn same(&mut self, one: Value, other: Value) -> Result<bool, Stop> {
        let mut waiting: Vec<(Slice, Slice)> = Vec::new();
        let mut pair = Some((one, other));
        while let Some((one, other)) = pair {
            match self.look(one, other)? {
                Looked::Same => {}
                Looked::Different => return Ok(false),
                Looked::AtTheirParts(one, other) => {
                    self.will_hold(waiting.len())?;
                    waiting.push((one, other));
                }
            }
            pair = self.next_pair(&mut waiting)?;
        }
        Ok(true)
    }

    fn next_pair(&self, waiting: &mut Vec<(Slice, Slice)>) -> Result<Option<(Value, Value)>, Stop> {
        while let Some((one, other)) = waiting.pop() {
            if let (Some((one, rest)), Some((other, rest_of_the_other))) =
                (split(one), split(other))
            {
                if rest.length > 0 {
                    waiting.push((rest, rest_of_the_other));
                }
                return Ok(Some((self.cell(one)?, self.cell(other)?)));
            }
        }
        Ok(None)
    }

    fn order(&mut self, left: Value, right: Value) -> Result<Ordering, Stop> {
        match (left, right) {
            (Value::Int(left), Value::Int(right)) => Ok(left.cmp(&right)),
            (Value::Decimal(left), Value::Decimal(right)) => Ok(left.compared(right)),
            (Value::Text(left), Value::Text(right)) => {
                self.count(left.length.min(right.length) / BYTES_OF_A_VALUE)?;
                Ok(self.values.text(left).cmp(self.values.text(right)))
            }
            _ => Err(Stop::mistake("two values without an order are compared")),
        }
    }

    pub(crate) fn comparison(&mut self, comparison: Comparison) -> Result<Value, Stop> {
        let right = self.pop()?;
        let left = self.pop()?;
        Ok(Value::Bool(match comparison {
            Comparison::Equal => self.same(left, right)?,
            Comparison::NotEqual => !self.same(left, right)?,
            Comparison::Less => self.order(left, right)?.is_lt(),
            Comparison::LessOrEqual => self.order(left, right)?.is_le(),
            Comparison::Greater => self.order(left, right)?.is_gt(),
            Comparison::GreaterOrEqual => self.order(left, right)?.is_ge(),
        }))
    }
}
