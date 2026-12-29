mod expressions;
mod items;
mod migration;
mod patterns;
mod snapshot;
mod types;

use std::mem;

use crate::fault::{Expected, Fault, Problem, DEEPEST_LEVEL};
use crate::lexer::is_one_name;
use crate::token::{Keyword, Kind, Sign, Token};
use crate::tree::{File, Name, Path, Span};

pub(crate) struct Parser {
    tokens: Vec<Token>,
    last: Token,
    position: usize,
    end_of_previous: usize,
    depth: usize,
    deepest: usize,
    records: bool,
}

fn is_lower(text: &str) -> bool {
    text.starts_with(|character: char| character.is_ascii_lowercase() || character == '_')
}

#[must_use]
pub fn is_the_name_of_a_value(text: &str) -> bool {
    is_lower(text) && is_one_name(text)
}

fn lower(name: Name) -> Result<Name, Fault> {
    if is_lower(&name.text) {
        Ok(name)
    } else {
        Err(Fault::at(Problem::LowerCase, name.span))
    }
}

impl Parser {
    pub(crate) fn new(tokens: Vec<Token>) -> Self {
        let last = tokens.last().cloned().unwrap_or(Token {
            kind: Kind::End,
            span: Span { start: 0, end: 0 },
        });
        Self {
            tokens,
            last,
            position: 0,
            end_of_previous: 0,
            depth: 0,
            deepest: 0,
            records: true,
        }
    }

    pub(crate) fn file(mut self, starts_of_lines: Vec<usize>) -> Result<File, Fault> {
        let mut items = Vec::new();
        while !self.is(&Kind::End) {
            items.push(self.item()?);
        }
        Ok(File {
            items,
            starts_of_lines,
        })
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.position).unwrap_or(&self.last)
    }

    fn kind(&self) -> &Kind {
        &self.peek().kind
    }

    fn start(&self) -> usize {
        self.peek().span.start
    }

    fn sign(&self) -> Option<Sign> {
        if let Kind::Sign(sign) = self.kind() {
            Some(*sign)
        } else {
            None
        }
    }

    fn keyword(&self) -> Option<Keyword> {
        if let Kind::Keyword(keyword) = self.kind() {
            Some(*keyword)
        } else {
            None
        }
    }

    fn advance(&mut self) -> Span {
        let span = self.peek().span;
        self.position += 1;
        self.end_of_previous = span.end;
        span
    }

    fn is(&self, kind: &Kind) -> bool {
        self.kind() == kind
    }

    fn is_sign(&self, sign: Sign) -> bool {
        self.sign() == Some(sign)
    }

    fn eat(&mut self, sign: Sign) -> bool {
        let found = self.is_sign(sign);
        if found {
            self.advance();
        }
        found
    }

    fn eat_keyword(&mut self, keyword: Keyword) -> bool {
        let found = self.keyword() == Some(keyword);
        if found {
            self.advance();
        }
        found
    }

    fn expect(&mut self, sign: Sign, expected: Expected) -> Result<Span, Fault> {
        if self.is_sign(sign) {
            Ok(self.advance())
        } else {
            Err(self.expected(expected))
        }
    }

    fn fault(&self, problem: Problem) -> Fault {
        let token = self.peek();
        if let Kind::Fault(found) = &token.kind {
            Fault::at(found.clone(), token.span)
        } else {
            Fault::at(problem, token.span)
        }
    }

    fn expected(&self, expected: Expected) -> Fault {
        self.fault(Problem::Expected(expected))
    }

    fn span_from(&self, start: usize) -> Span {
        Span {
            start,
            end: self.end_of_previous,
        }
    }

    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> Result<T, Fault>) -> Result<T, Fault> {
        if self.depth > DEEPEST_LEVEL {
            return Err(self.fault(Problem::TooDeep));
        }
        self.depth += 1;
        self.deepest = self.deepest.max(self.depth);
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn row<T>(&mut self, parse: impl FnOnce(&mut Self) -> Result<T, Fault>) -> Result<T, Fault> {
        let beside = mem::replace(&mut self.deepest, self.depth);
        let result = parse(self);
        self.deepest = self.deepest.max(beside);
        result
    }

    fn next_part_of_the_row(&mut self) -> Result<(), Fault> {
        if self.deepest > DEEPEST_LEVEL {
            return Err(self.fault(Problem::TooDeep));
        }
        self.deepest += 1;
        Ok(())
    }

    fn with_records<T>(
        &mut self,
        allowed: bool,
        parse: impl FnOnce(&mut Self) -> Result<T, Fault>,
    ) -> Result<T, Fault> {
        let outer = mem::replace(&mut self.records, allowed);
        let result = parse(self);
        self.records = outer;
        result
    }

    fn entries<T>(
        &mut self,
        close: Sign,
        mut entry: impl FnMut(&mut Self) -> Result<T, Fault>,
    ) -> Result<Vec<T>, Fault> {
        self.with_records(true, |parser| {
            let mut list = Vec::new();
            while !parser.eat(close) {
                list.push(entry(parser)?);
                if !parser.eat(Sign::Comma) {
                    parser.expect(close, Expected::CommaOr(close))?;
                    break;
                }
            }
            Ok(list)
        })
    }

    fn one_or_more<T>(
        &mut self,
        close: Sign,
        mut entry: impl FnMut(&mut Self) -> Result<T, Fault>,
    ) -> Result<Vec<T>, Fault> {
        self.with_records(true, |parser| {
            let mut list = vec![entry(parser)?];
            if parser.eat(Sign::Comma) {
                list.extend(parser.entries(close, entry)?);
            } else {
                parser.expect(close, Expected::CommaOr(close))?;
            }
            Ok(list)
        })
    }

    fn any_name(&mut self, expected: Expected) -> Result<Name, Fault> {
        let token = self.peek();
        if let Kind::Name(text) = &token.kind {
            let name = Name {
                text: text.clone(),
                span: token.span,
            };
            self.advance();
            return Ok(name);
        }
        if let Kind::Keyword(keyword) = token.kind {
            return Err(Fault::at(Problem::Keyword(keyword), token.span));
        }
        Err(self.expected(expected))
    }

    fn lower_name(&mut self, expected: Expected) -> Result<Name, Fault> {
        let name = self.any_name(expected)?;
        lower(name)
    }

    fn upper_name(&mut self, expected: Expected) -> Result<Name, Fault> {
        let name = self.any_name(expected)?;
        if is_lower(&name.text) {
            Err(Fault::at(Problem::UpperCase, name.span))
        } else {
            Ok(name)
        }
    }

    fn path(&mut self, first: Name) -> Result<Path, Fault> {
        let start = first.span.start;
        let mut names = vec![first];
        while self.eat(Sign::DoubleColon) {
            names.push(self.any_name(Expected::Name)?);
        }
        Ok(Path {
            names,
            span: self.span_from(start),
        })
    }
}
