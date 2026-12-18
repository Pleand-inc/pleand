use pleand_syntax::{Pattern as PatternOfAFile, PatternKind};

use crate::compiler::Compiler;
use crate::machine::{Machine, Stop};
use crate::program::Pattern;
use crate::values::{Slice, Value};

pub(crate) fn names_of_a_pattern(pattern: &PatternOfAFile) -> Vec<usize> {
    let of_each = |patterns: &[PatternOfAFile]| {
        patterns
            .iter()
            .flat_map(names_of_a_pattern)
            .collect::<Vec<_>>()
    };
    match &pattern.kind {
        PatternKind::Any | PatternKind::Int(_) | PatternKind::Text(_) | PatternKind::Bool(_) => {
            Vec::new()
        }
        PatternKind::Name(_) => vec![pattern.span.start],
        PatternKind::Variant { patterns, .. } | PatternKind::Tuple(patterns) => of_each(patterns),
        PatternKind::List { patterns, rest } => {
            let mut names = of_each(patterns);
            names.extend(rest.iter().map(|rest| rest.span.start));
            names
        }
    }
}

impl Compiler {
    pub(crate) fn pattern(&mut self, pattern: &PatternOfAFile) -> usize {
        let read = self.read_pattern(pattern);
        self.program.patterns.push(read);
        self.program.patterns.len() - 1
    }

    fn patterns(&mut self, patterns: &[PatternOfAFile]) -> Slice {
        let read: Vec<Pattern> = patterns
            .iter()
            .map(|pattern| self.read_pattern(pattern))
            .collect();
        let start = self.program.patterns.len();
        self.program.patterns.extend(read);
        Slice {
            start,
            length: patterns.len(),
        }
    }

    fn read_pattern(&mut self, pattern: &PatternOfAFile) -> Pattern {
        match &pattern.kind {
            PatternKind::Any => Pattern::Any,
            PatternKind::Name(_) => Pattern::Name,
            PatternKind::Int(number) => Pattern::Equal(Value::Int(*number)),
            PatternKind::Text(text) => {
                Pattern::Equal(Value::Text(self.program.values.add_text(text)))
            }
            PatternKind::Bool(value) => Pattern::Equal(Value::Bool(*value)),
            PatternKind::Variant { path, patterns } => {
                let variant = self
                    .meaning(path.span.start)
                    .and_then(|meaning| self.variant_of(meaning))
                    .unwrap_or(usize::MAX);
                Pattern::Variant(variant, self.patterns(patterns))
            }
            PatternKind::Tuple(patterns) => Pattern::Tuple(self.patterns(patterns)),
            PatternKind::List { patterns, rest } => {
                let patterns = self.patterns(patterns);
                if rest.is_some() {
                    Pattern::ListWithARest(patterns)
                } else {
                    Pattern::List(patterns)
                }
            }
        }
    }
}

impl Machine {
    pub(crate) fn fits(&mut self, pattern: usize, value: Value) -> Result<bool, Stop> {
        self.count(1)?;
        let pattern = self
            .program
            .patterns
            .get(pattern)
            .copied()
            .ok_or(Stop::mistake("a case has no pattern"))?;
        match (pattern, value) {
            (Pattern::Any, _) => Ok(true),
            (Pattern::Name, _) => {
                self.stack.push(value);
                Ok(true)
            }
            (Pattern::Equal(wanted), _) => self.same(wanted, value),
            (Pattern::Variant(wanted, patterns), Value::Variant { variant, start }) => {
                if wanted != variant {
                    return Ok(false);
                }
                let parts = self.values.values_of_a_variant(variant, start);
                self.each_fits(patterns, parts)
            }
            (Pattern::Tuple(patterns), Value::Tuple(parts)) => self.each_fits(patterns, parts),
            (Pattern::List(patterns), Value::List(parts)) => {
                if parts.length != patterns.length {
                    return Ok(false);
                }
                self.each_fits(patterns, parts)
            }
            (Pattern::ListWithARest(patterns), Value::List(parts)) => {
                let Some(left) = parts.length.checked_sub(patterns.length) else {
                    return Ok(false);
                };
                let fits = self.each_fits(patterns, parts)?;
                self.stack.push(Value::List(Slice {
                    start: parts.start + patterns.length,
                    length: left,
                }));
                Ok(fits)
            }
            (
                Pattern::Variant(..)
                | Pattern::Tuple(_)
                | Pattern::List(_)
                | Pattern::ListWithARest(_),
                _,
            ) => Err(Stop::mistake(
                "a pattern stands for a value of another type",
            )),
        }
    }

    fn each_fits(&mut self, patterns: Slice, parts: Slice) -> Result<bool, Stop> {
        for place in 0..patterns.length {
            let value = self.cell(parts.start + place)?;
            if !self.fits(patterns.start + place, value)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
