use crate::fault::Problem;
use crate::instruction::Over;
use crate::machine::{Machine, Stop};
use crate::values::{Slice, Value};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Loop {
    list: Slice,
    function: Value,
    place: usize,
    floor: usize,
}

impl Machine {
    pub(crate) fn begin(&mut self, over: Over) -> Result<(), Stop> {
        let function = self.pop()?;
        let start = match over {
            Over::Fold => Some(self.pop()?),
            Over::Map | Over::Filter | Over::FlatMap => None,
        };
        let list = self.pop_list()?;
        self.loops.push(Loop {
            list,
            function,
            place: 0,
            floor: self.stack.len(),
        });
        self.stack.extend(start);
        Ok(())
    }

    pub(crate) fn next(&mut self, over: Over, skip: usize) -> Result<(), Stop> {
        let Some(current) = self.loops.last_mut() else {
            return Err(Stop::mistake("no list is gone through"));
        };
        let Loop {
            list,
            function,
            place,
            floor,
        } = *current;
        if place == list.length {
            self.loops.pop();
            self.skip(skip);
            if over != Over::Fold {
                let made = self.collect(floor);
                self.stack.push(Value::List(made));
            }
            return Ok(());
        }
        current.place += 1;
        let value = self.cell(list.start + place)?;
        if over == Over::Fold {
            let before = self.pop()?;
            self.stack.extend([function, before, value]);
            return self.call(2);
        }
        self.stack.extend([function, value]);
        self.call(1)
    }

    pub(crate) fn keep(&mut self, over: Over) -> Result<(), Stop> {
        match over {
            Over::Map | Over::Fold => {}
            Over::Filter => {
                if self.pop_bool()? {
                    let current = self
                        .loops
                        .last()
                        .copied()
                        .ok_or(Stop::mistake("no list is gone through"))?;
                    let value =
                        self.cell((current.list.start + current.place).saturating_sub(1))?;
                    self.stack.push(value);
                }
            }
            Over::FlatMap => {
                let list = self.pop_list()?;
                self.count(list.length)?;
                self.will_hold(list.length)?;
                let values = self.values.parts(list);
                self.stack.extend_from_slice(values);
            }
        }
        Ok(())
    }

    pub(crate) fn zip(&mut self) -> Result<Value, Stop> {
        let other = self.pop_list()?;
        let one = self.pop_list()?;
        if one.length != other.length {
            return Err(Stop::Fault(Problem::ListsOfTwoLengths(
                one.length,
                other.length,
            )));
        }
        self.count(one.length)?;
        self.will_hold(one.length.saturating_mul(3))?;
        let first = self.values.cells.len();
        for place in 0..one.length {
            let pair = [
                self.cell(one.start + place)?,
                self.cell(other.start + place)?,
            ];
            self.values.add(&pair);
        }
        let start = self.values.cells.len();
        self.values.cells.extend((0..one.length).map(|place| {
            Value::Tuple(Slice {
                start: first + 2 * place,
                length: 2,
            })
        }));
        Ok(Value::List(Slice {
            start,
            length: one.length,
        }))
    }

    pub(crate) fn contains(&mut self) -> Result<Value, Stop> {
        let wanted = self.pop()?;
        let list = self.pop_list()?;
        for place in 0..list.length {
            let value = self.cell(list.start + place)?;
            if self.same(value, wanted)? {
                return Ok(Value::Bool(true));
            }
        }
        Ok(Value::Bool(false))
    }

    pub(crate) fn length(&mut self) -> Result<Value, Stop> {
        let length = self.pop_list()?.length;
        i64::try_from(length)
            .map(Value::Int)
            .or(Err(Stop::mistake("a list is longer than an `Int`")))
    }

    pub(crate) fn range(&mut self) -> Result<Value, Stop> {
        let end = self.pop_int()?;
        let first = self.pop_int()?;
        let start = self.values.cells.len();
        if end > first {
            let count = usize::try_from(i128::from(end) - i128::from(first))
                .or(Err(self.too_many_values()))?;
            self.will_hold(count)?;
            self.count(count)?;
            self.values.cells.extend((first..end).map(Value::Int));
        }
        Ok(Value::List(Slice {
            start,
            length: self.values.cells.len() - start,
        }))
    }
}
