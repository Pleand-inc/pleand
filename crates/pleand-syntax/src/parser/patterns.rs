use super::{is_lower, Parser};
use crate::fault::{Expected, Fault, Problem};
use crate::token::{Keyword, Kind, Sign};
use crate::tree::{Pattern, PatternKind};

impl Parser {
    pub(super) fn pattern(&mut self) -> Result<Pattern, Fault> {
        self.nested(Self::pattern_form)
    }

    fn pattern_form(&mut self) -> Result<Pattern, Fault> {
        let start = self.start();
        let kind = if let Some(value) = self.int() {
            PatternKind::Int(value)
        } else if self.eat(Sign::Minus) {
            let Some(value) = self.int() else {
                return Err(self.expected(Expected::Pattern));
            };
            PatternKind::Int(-value)
        } else if self.eat_keyword(Keyword::True) {
            PatternKind::Bool(true)
        } else if self.eat_keyword(Keyword::False) {
            PatternKind::Bool(false)
        } else if self.is(&Kind::TextOpen) {
            PatternKind::Text(self.text_pattern()?)
        } else if self.eat(Sign::OpenParen) {
            let patterns = self.entries(Sign::CloseParen, Self::pattern)?;
            if patterns.len() < 2 {
                return Err(Fault::at(
                    Problem::ShortTupleOfPatterns,
                    self.span_from(start),
                ));
            }
            PatternKind::Tuple(patterns)
        } else if self.eat(Sign::OpenBracket) {
            self.list_pattern()?
        } else {
            self.name_pattern()?
        };
        Ok(Pattern {
            kind,
            span: self.span_from(start),
        })
    }

    pub(super) fn int(&mut self) -> Option<i64> {
        if let Kind::Int(value) = self.kind() {
            let value = *value;
            self.advance();
            Some(value)
        } else {
            None
        }
    }

    fn text_pattern(&mut self) -> Result<String, Fault> {
        self.text_without_an_expression(Problem::ExpressionInPattern)
    }

    pub(super) fn text_without_an_expression(&mut self, problem: Problem) -> Result<String, Fault> {
        self.advance();
        let chars = self.text_chars().unwrap_or_default();
        if self.is(&Kind::InterpolationOpen) {
            return Err(self.fault(problem));
        }
        self.close_of_text()?;
        Ok(chars)
    }

    fn list_pattern(&mut self) -> Result<PatternKind, Fault> {
        let mut rest = None;
        let patterns = self.entries(Sign::CloseBracket, |parser| {
            if rest.is_some() {
                return Err(parser.fault(Problem::AfterTheLastEntry));
            }
            if parser.eat(Sign::TwoPoints) {
                rest = Some(parser.lower_name(Expected::NameAfterDots)?);
                return Ok(None);
            }
            parser.pattern().map(Some)
        })?;
        Ok(PatternKind::List {
            patterns: patterns.into_iter().flatten().collect(),
            rest,
        })
    }

    fn name_pattern(&mut self) -> Result<PatternKind, Fault> {
        let first = self.any_name(Expected::Pattern)?;
        let path = self.path(first)?;
        if let [only] = path.names.as_slice() {
            if only.text == "_" {
                return Ok(PatternKind::Any);
            }
            if is_lower(&only.text) {
                return Ok(PatternKind::Name(only.text.clone()));
            }
        }
        let patterns = if self.eat(Sign::OpenParen) {
            self.one_or_more(Sign::CloseParen, Self::pattern)?
        } else {
            Vec::new()
        };
        Ok(PatternKind::Variant { path, patterns })
    }
}
