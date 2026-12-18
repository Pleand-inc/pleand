use pleand_names::BuiltInFunction;

use crate::decimal::Decimal;
use crate::fault::Problem;
use crate::instruction::Arithmetic;
use crate::machine::{Machine, Stop};
use crate::values::{held_by_a_text, Slice, Value};

fn sign_of(operation: Arithmetic) -> &'static str {
    match operation {
        Arithmetic::Add => "+",
        Arithmetic::Subtract => "-",
        Arithmetic::Multiply => "*",
    }
}

fn over_ints(operation: Arithmetic, left: i64, right: i64) -> Option<i64> {
    match operation {
        Arithmetic::Add => left.checked_add(right),
        Arithmetic::Subtract => left.checked_sub(right),
        Arithmetic::Multiply => left.checked_mul(right),
    }
}

fn over_decimals(operation: Arithmetic, left: Decimal, right: Decimal) -> Option<Decimal> {
    match operation {
        Arithmetic::Add => left.plus(right),
        Arithmetic::Subtract => left.minus(right),
        Arithmetic::Multiply => left.times(right),
    }
}

enum Part {
    Held(Slice),
    Written(String),
}

impl Part {
    fn bytes(&self) -> usize {
        match self {
            Self::Held(text) => text.length,
            Self::Written(text) => text.len(),
        }
    }
}

impl Machine {
    pub(crate) fn arithmetic(&mut self, operation: Arithmetic) -> Result<Value, Stop> {
        let right = self.pop()?;
        let left = self.pop()?;
        match (left, right) {
            (Value::Int(left), Value::Int(right)) => over_ints(operation, left, right)
                .map(Value::Int)
                .ok_or_else(|| {
                    Stop::Fault(Problem::IntBeyond64Bits(format!(
                        "{left} {} {right}",
                        sign_of(operation)
                    )))
                }),
            (Value::Decimal(left), Value::Decimal(right)) => over_decimals(operation, left, right)
                .map(Value::Decimal)
                .ok_or_else(|| {
                    Stop::Fault(Problem::DecimalBeyond38Digits(format!(
                        "{left} {} {right}",
                        sign_of(operation)
                    )))
                }),
            _ => Err(Stop::mistake("an operator takes two values of other types")),
        }
    }

    pub(crate) fn negate(&mut self) -> Result<Value, Stop> {
        let value = self.pop()?;
        if let Value::Decimal(number) = value {
            return Ok(Value::Decimal(number.negated()));
        }
        let Value::Int(number) = value else {
            return Err(Stop::mistake("`-` takes a value of another type"));
        };
        number
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(|| Stop::Fault(Problem::IntBeyond64Bits(format!("-({number})"))))
    }

    pub(crate) fn division(&mut self, function: BuiltInFunction) -> Result<Value, Stop> {
        let divisor = self.pop_int()?;
        let number = self.pop_int()?;
        let operation = format!("{}({number}, {divisor})", function.name());
        if divisor == 0 {
            return Err(Stop::Fault(Problem::DivisionByZero(operation)));
        }
        if function == BuiltInFunction::Rem {
            return Ok(Value::Int(number.wrapping_rem(divisor)));
        }
        number
            .checked_div(divisor)
            .map(Value::Int)
            .ok_or(Stop::Fault(Problem::IntBeyond64Bits(operation)))
    }

    pub(crate) fn round(&mut self) -> Result<Value, Stop> {
        let places = self.pop_int()?;
        let Value::Decimal(number) = self.pop()? else {
            return Err(Stop::mistake("`round` takes a value of another type"));
        };
        if places < 0 {
            return Err(Stop::Fault(Problem::PlacesBelowZero(places)));
        }
        u8::try_from(places)
            .map_or(Some(number), |places| number.rounded(places))
            .map(Value::Decimal)
            .ok_or(Stop::mistake("a rounded `Decimal` has too many digits"))
    }

    fn written(&self, value: Value) -> Result<Part, Stop> {
        match value {
            Value::Text(text) => Ok(Part::Held(text)),
            Value::Int(number) => Ok(Part::Written(number.to_string())),
            Value::Decimal(number) => Ok(Part::Written(number.to_string())),
            Value::Variant { variant, start } => {
                let (name, _) = self.values.variant(variant, start);
                Ok(Part::Written(name.to_owned()))
            }
            Value::Bool(_)
            | Value::List(_)
            | Value::Tuple(_)
            | Value::Record { .. }
            | Value::Function { .. }
            | Value::Secret(_)
            | Value::Records(_)
            | Value::Later { .. }
            | Value::LeftOut => Err(Stop::mistake("a text takes a value of another type")),
        }
    }

    pub(crate) fn join(&mut self, count: usize) -> Result<Value, Stop> {
        let first = self.stack.len().saturating_sub(count);
        let parts = self
            .stack
            .iter()
            .skip(first)
            .map(|value| self.written(*value))
            .collect::<Result<Vec<_>, _>>()?;
        self.stack.truncate(first);
        let length = parts.iter().map(Part::bytes).sum();
        let held = held_by_a_text(length);
        self.will_hold(held)?;
        let start = self.values.text.len();
        for part in parts {
            match part {
                Part::Held(text) => self
                    .values
                    .text
                    .extend_from_within(text.start..text.start + text.length),
                Part::Written(text) => self.values.text.push_str(&text),
            }
        }
        self.values.held_by_texts += held;
        Ok(Value::Text(Slice { start, length }))
    }
}
