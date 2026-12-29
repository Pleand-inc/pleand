use pleand_names::BuiltInFunction;
use pleand_syntax::Span;

use crate::instruction::Instruction;
use crate::values::{Slice, Value, Values};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Place {
    pub(crate) file: usize,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

impl Place {
    pub(crate) fn span(self) -> Span {
        Span {
            start: self.start,
            end: self.end,
        }
    }

    pub(crate) fn holds(self, other: Self) -> bool {
        self.file == other.file && self.start <= other.start && other.end <= self.end
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Function {
    Written(usize),
    Variant(usize),
    BuiltIn(BuiltInFunction),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Pattern {
    Any,
    Name,
    Equal(Value),
    Variant(usize, Slice),
    Tuple(Slice),
    List(Slice),
    ListWithARest(Slice),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Source {
    Written(usize),
    Base(usize),
    Absent(Value),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Plan {
    pub(crate) ty: usize,
    pub(crate) written: usize,
    pub(crate) fields: Slice,
}

#[derive(Debug, Clone)]
pub(crate) struct Item {
    pub(crate) start: usize,
    pub(crate) place: Place,
    pub(crate) name: String,
}

#[derive(Debug, Clone)]
pub(crate) enum EntryOfABlock {
    Named {
        name: String,
        place: Place,
        place_of_the_value: Place,
        item: usize,
    },
    Spread {
        place: Place,
        item: usize,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct BlockOfEntries {
    pub(crate) name: String,
    pub(crate) place: Place,
    pub(crate) entries: Vec<EntryOfABlock>,
}

#[derive(Debug, Clone)]
pub(crate) enum Step {
    Let { name: String, item: usize },
    Manage(BlockOfEntries),
    Environment(BlockOfEntries),
}

#[derive(Debug, Clone, Default)]
pub struct Program {
    pub(crate) files: Vec<String>,
    pub(crate) code: Vec<Instruction>,
    pub(crate) places: Vec<Place>,
    pub(crate) functions: Vec<Function>,
    pub(crate) patterns: Vec<Pattern>,
    pub(crate) plans: Vec<Plan>,
    pub(crate) sources: Vec<Source>,
    pub(crate) items: Vec<Item>,
    pub(crate) steps: Vec<(usize, Step)>,
    pub(crate) values: Values,
}
