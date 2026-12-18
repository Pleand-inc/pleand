use std::mem;

use pleand_names::BuiltInFunction;

use crate::fault::Problem;
use crate::instruction::Instruction;
use crate::lists::Loop;
use crate::program::{Function, Program};
use crate::values::{Slice, Value, Values};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub steps: usize,
    pub values: usize,
}

impl Limits {
    pub const OF_A_PROJECT: Self = Self {
        steps: 1_000_000_000,
        values: 10_000_000,
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Stop {
    Fault(Problem),
    Followed,
}

impl Stop {
    pub(crate) fn mistake(cause: &'static str) -> Self {
        Self::Fault(Problem::MistakeOfPleand(cause))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ValueOfAnItem {
    NotYet,
    Held(Value),
    Faulty,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame {
    back: usize,
    floor: usize,
    captured: usize,
    pub(crate) item: Option<usize>,
}

pub(crate) struct Machine {
    pub(crate) program: Program,
    pub(crate) values: Values,
    pub(crate) stack: Vec<Value>,
    pub(crate) frames: Vec<Frame>,
    pub(crate) loops: Vec<Loop>,
    pub(crate) items: Vec<ValueOfAnItem>,
    pub(crate) current: usize,
    at: usize,
    steps: usize,
    limits: Limits,
}

impl Machine {
    pub(crate) fn new(mut program: Program, limits: Limits) -> Self {
        let values = mem::take(&mut program.values);
        let items = program.items.len();
        Self {
            program,
            values,
            stack: Vec::new(),
            frames: Vec::new(),
            loops: Vec::new(),
            items: vec![ValueOfAnItem::NotYet; items],
            current: 0,
            at: 0,
            steps: 0,
            limits,
        }
    }

    pub(crate) fn count(&mut self, steps: usize) -> Result<(), Stop> {
        self.steps = self.steps.saturating_add(steps);
        if self.steps > self.limits.steps {
            return Err(Stop::Fault(Problem::MoreSteps(self.limits.steps)));
        }
        Ok(())
    }

    pub(crate) fn too_many_values(&self) -> Stop {
        Stop::Fault(Problem::MoreValues(self.limits.values))
    }

    pub(crate) fn will_hold(&self, more: usize) -> Result<(), Stop> {
        let waiting = self.stack.len() + self.frames.len() + self.loops.len();
        if (self.values.held() + waiting).saturating_add(more) > self.limits.values {
            return Err(self.too_many_values());
        }
        Ok(())
    }

    pub(crate) fn pop(&mut self) -> Result<Value, Stop> {
        self.stack
            .pop()
            .ok_or(Stop::mistake("an instruction finds no value"))
    }

    pub(crate) fn pop_bool(&mut self) -> Result<bool, Stop> {
        let Value::Bool(value) = self.pop()? else {
            return Err(Stop::mistake("a `Bool` was expected"));
        };
        Ok(value)
    }

    pub(crate) fn pop_int(&mut self) -> Result<i64, Stop> {
        let Value::Int(value) = self.pop()? else {
            return Err(Stop::mistake("an `Int` was expected"));
        };
        Ok(value)
    }

    pub(crate) fn pop_list(&mut self) -> Result<Slice, Stop> {
        let Value::List(value) = self.pop()? else {
            return Err(Stop::mistake("a list was expected"));
        };
        Ok(value)
    }

    pub(crate) fn cell(&self, place: usize) -> Result<Value, Stop> {
        self.values
            .cells
            .get(place)
            .copied()
            .ok_or(Stop::mistake("a value is held nowhere"))
    }

    fn frame(&self) -> Result<Frame, Stop> {
        self.frames
            .last()
            .copied()
            .ok_or(Stop::mistake("an instruction stands in no call"))
    }

    pub(crate) fn skip(&mut self, count: usize) {
        self.at += count;
    }

    pub(crate) fn back(&mut self, count: usize) {
        self.at = self.at.saturating_sub(count);
    }

    pub(crate) fn value_of_an_item(&mut self, item: usize) -> Result<Value, Stop> {
        self.use_item(item)?;
        while !self.frames.is_empty() {
            self.current = self.at;
            self.count(1)?;
            self.will_hold(0)?;
            let instruction = self
                .program
                .code
                .get(self.at)
                .copied()
                .ok_or(Stop::mistake("the evaluation left its instructions"))?;
            self.at += 1;
            self.carry_out(instruction)?;
        }
        self.pop()
    }

    pub(crate) fn leave_every_call(&mut self) -> Option<usize> {
        let mut innermost = None;
        while let Some(frame) = self.frames.pop() {
            innermost = innermost.or(frame.item);
            if let Some(held) = frame.item.and_then(|item| self.items.get_mut(item)) {
                *held = ValueOfAnItem::Faulty;
            }
        }
        self.loops.clear();
        self.stack.clear();
        innermost
    }

    fn use_item(&mut self, item: usize) -> Result<(), Stop> {
        match self.items.get(item) {
            Some(ValueOfAnItem::Held(value)) => self.stack.push(*value),
            Some(ValueOfAnItem::Faulty) => return Err(Stop::Followed),
            Some(ValueOfAnItem::NotYet) | None => {
                let start = self
                    .program
                    .items
                    .get(item)
                    .map(|item| item.start)
                    .ok_or(Stop::mistake("a name stands for no item"))?;
                self.frames.push(Frame {
                    back: self.at,
                    floor: self.stack.len(),
                    captured: 0,
                    item: Some(item),
                });
                self.stack.push(Value::LeftOut);
                self.at = start;
            }
        }
        Ok(())
    }

    pub(crate) fn call(&mut self, arguments: usize) -> Result<(), Stop> {
        let floor = self
            .stack
            .len()
            .checked_sub(arguments + 1)
            .ok_or(Stop::mistake("a call has too few values"))?;
        let Some(Value::Function { function, start }) = self.stack.get(floor).copied() else {
            return Err(Stop::mistake("what is called is no function"));
        };
        let value = match self.program.functions.get(function).copied() {
            Some(Function::Written(code)) => {
                self.frames.push(Frame {
                    back: self.at,
                    floor,
                    captured: start,
                    item: None,
                });
                self.at = code;
                return Ok(());
            }
            Some(Function::Variant(variant)) => {
                self.will_hold(arguments)?;
                let start = self.values.cells.len();
                self.values.cells.extend(self.stack.drain(floor + 1..));
                Value::Variant { variant, start }
            }
            Some(Function::BuiltIn(function)) => self.built_in(function)?,
            None => return Err(Stop::mistake("a function has no instructions")),
        };
        self.stack.truncate(floor);
        self.stack.push(value);
        Ok(())
    }

    fn built_in(&mut self, function: BuiltInFunction) -> Result<Value, Stop> {
        match function {
            BuiltInFunction::Div | BuiltInFunction::Rem => self.division(function),
            BuiltInFunction::Round => self.round(),
            BuiltInFunction::Range => self.range(),
            BuiltInFunction::Secret => {
                let Value::Text(name) = self.pop()? else {
                    return Err(Stop::mistake("a secret has no name"));
                };
                Ok(Value::Secret(name))
            }
            BuiltInFunction::Postgres => {
                let Value::Secret(name) = self.pop()? else {
                    return Err(Stop::mistake("`postgres` takes no secret"));
                };
                Ok(Value::Records(name))
            }
        }
    }

    fn leave(&mut self) -> Result<(), Stop> {
        let value = self.pop()?;
        let frame = self.frame()?;
        self.frames.pop();
        self.stack.truncate(frame.floor);
        self.stack.push(value);
        self.at = frame.back;
        if let Some(held) = frame.item.and_then(|item| self.items.get_mut(item)) {
            *held = ValueOfAnItem::Held(value);
        }
        Ok(())
    }

    fn decide(&mut self, goes_on: bool, skip: usize) -> Result<(), Stop> {
        let value = self.pop_bool()?;
        if value != goes_on {
            self.stack.push(Value::Bool(value));
            self.skip(skip);
        }
        Ok(())
    }

    fn drop_below(&mut self, count: usize) -> Result<(), Stop> {
        let value = self.pop()?;
        let left = self.stack.len().saturating_sub(count);
        self.stack.truncate(left);
        self.stack.push(value);
        Ok(())
    }

    fn gather(&mut self, count: usize) -> Result<Slice, Stop> {
        let first = self
            .stack
            .len()
            .checked_sub(count)
            .ok_or(Stop::mistake("a list has too few values"))?;
        Ok(self.collect(first))
    }

    pub(crate) fn collect(&mut self, first: usize) -> Slice {
        let start = self.values.cells.len();
        self.values.cells.extend(self.stack.drain(first..));
        Slice {
            start,
            length: self.values.cells.len() - start,
        }
    }

    fn name(&mut self, place: usize) -> Result<Value, Stop> {
        let frame = self.frame()?;
        self.stack
            .get(frame.floor + 1 + place)
            .copied()
            .ok_or(Stop::mistake("a name has no value"))
    }

    fn carry_out(&mut self, instruction: Instruction) -> Result<(), Stop> {
        let value = match instruction {
            Instruction::Constant(value) => value,
            Instruction::Local(place) => self.name(place)?,
            Instruction::Captured(place) => self.cell(self.frame()?.captured + place)?,
            Instruction::Item(item) => return self.use_item(item),
            Instruction::Text(parts) => self.join(parts)?,
            Instruction::List(count) => Value::List(self.gather(count)?),
            Instruction::Tuple(count) => Value::Tuple(self.gather(count)?),
            Instruction::Record { plan, takes } => self.make_record(plan, takes)?,
            Instruction::Function { function, captured } => Value::Function {
                function,
                start: self.gather(captured)?.start,
            },
            Instruction::Field(name) => self.field(name)?,
            Instruction::Call(arguments) => return self.call(arguments),
            Instruction::Negate => self.negate()?,
            Instruction::Not => Value::Bool(!self.pop_bool()?),
            Instruction::Arithmetic(operation) => self.arithmetic(operation)?,
            Instruction::Comparison(comparison) => self.comparison(comparison)?,
            Instruction::Begin(over) => return self.begin(over),
            Instruction::Next { over, skip } => return self.next(over, skip),
            Instruction::Keep(over) => return self.keep(over),
            Instruction::Back(count) => {
                self.back(count);
                return Ok(());
            }
            Instruction::Zip => self.zip()?,
            Instruction::Contains => self.contains()?,
            Instruction::Length => self.length()?,
            Instruction::And(skip) => return self.decide(true, skip),
            Instruction::Or(skip) => return self.decide(false, skip),
            Instruction::Unless(skip) => {
                if !self.pop_bool()? {
                    self.skip(skip);
                }
                return Ok(());
            }
            Instruction::Skip(count) => {
                self.skip(count);
                return Ok(());
            }
            Instruction::Fits { pattern, skip } => return self.try_case(pattern, skip),
            Instruction::DropBelow(count) => return self.drop_below(count),
            Instruction::Return => return self.leave(),
            Instruction::Impossible(cause) => return Err(Stop::mistake(cause)),
        };
        self.stack.push(value);
        Ok(())
    }

    fn try_case(&mut self, pattern: usize, skip: usize) -> Result<(), Stop> {
        let height = self.stack.len();
        let value = self
            .stack
            .last()
            .copied()
            .ok_or(Stop::mistake("a `match` has no value"))?;
        if !self.fits(pattern, value)? {
            self.stack.truncate(height);
            self.skip(skip);
        }
        Ok(())
    }
}
