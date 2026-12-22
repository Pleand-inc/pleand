use super::Parser;
use crate::fault::{Expected, Fault, Problem};
use crate::snapshot::{WrittenAddress, WrittenField, WrittenThing, WrittenValue};
use crate::token::{Keyword, Kind, Sign};
use crate::tree::{Name, Span};

const FIRST_WORD: &str = "snapshot";
const SECRET: &str = "secret";

impl Parser {
    pub(crate) fn first_line_of_a_snapshot(&mut self) -> Result<Span, Fault> {
        let expected = Expected::FirstLineOfASnapshot;
        self.word(FIRST_WORD, expected)?;
        self.name_of_a_migration(expected)
    }

    pub(super) fn is_the_word(&self, word: &str) -> bool {
        matches!(self.kind(), Kind::Name(name) if name == word)
    }

    pub(super) fn word(&mut self, word: &str, expected: Expected) -> Result<(), Fault> {
        if !self.is_the_word(word) {
            return Err(self.expected(expected));
        }
        self.advance();
        Ok(())
    }

    pub(super) fn name_of_a_migration(&mut self, expected: Expected) -> Result<Span, Fault> {
        let start = self.start();
        if self.int().is_none() || self.start() != self.end_of_previous {
            return Err(self.expected(expected));
        }
        self.any_name(expected)?;
        Ok(self.span_from(start))
    }

    pub(crate) fn written_things(&mut self) -> Result<Vec<WrittenThing>, Fault> {
        let mut things = Vec::new();
        while !self.is(&Kind::End) {
            things.push(self.written_thing()?);
        }
        Ok(things)
    }

    fn written_thing(&mut self) -> Result<WrittenThing, Fault> {
        let address = self.next_address()?;
        let provider = self.lower_name(Expected::TypeWithItsProvider)?;
        self.expect(Sign::DoubleColon, Expected::TypeWithItsProvider)?;
        let ty = self.upper_name(Expected::TypeWithItsProvider)?;
        Ok(WrittenThing {
            address,
            provider,
            ty,
            fields: self.written_fields()?,
        })
    }

    pub(super) fn next_address(&mut self) -> Result<WrittenAddress, Fault> {
        let target = self.lower_name(Expected::Address)?;
        self.written_address(target)
    }

    pub(super) fn written_address(&mut self, target: Name) -> Result<WrittenAddress, Fault> {
        let start = target.span.start;
        self.expect(Sign::Point, Expected::Address)?;
        let name = self.lower_name(Expected::NameAfterPoint)?;
        Ok(WrittenAddress {
            target: target.text,
            name: name.text,
            span: self.span_from(start),
        })
    }

    pub(super) fn written_fields(&mut self) -> Result<Vec<WrittenField>, Fault> {
        self.expect(Sign::OpenBrace, Expected::Sign(Sign::OpenBrace))?;
        self.entries(Sign::CloseBrace, Self::written_field)
    }

    pub(super) fn name_of_a_written_field(&mut self) -> Result<String, Fault> {
        let name = self.lower_name(Expected::Name)?;
        self.expect(Sign::Colon, Expected::Sign(Sign::Colon))?;
        Ok(name.text)
    }

    fn written_field(&mut self) -> Result<WrittenField, Fault> {
        Ok(WrittenField {
            name: self.name_of_a_written_field()?,
            value: self.written_value()?,
        })
    }

    pub(super) fn written_value(&mut self) -> Result<WrittenValue, Fault> {
        if let Some(number) = self.int() {
            return Ok(WrittenValue::Int(number));
        }
        if self.eat_keyword(Keyword::True) {
            return Ok(WrittenValue::Bool(true));
        }
        if self.eat_keyword(Keyword::False) {
            return Ok(WrittenValue::Bool(false));
        }
        if self.is(&Kind::TextOpen) {
            return self.plain_text().map(WrittenValue::Text);
        }
        let first = self.lower_name(Expected::PlainValue)?;
        if first.text == SECRET && self.eat(Sign::OpenParen) {
            if !self.is(&Kind::TextOpen) {
                return Err(self.expected(Expected::PlainValue));
            }
            let name = self.plain_text()?;
            self.expect(Sign::CloseParen, Expected::Sign(Sign::CloseParen))?;
            return Ok(WrittenValue::Secret(name));
        }
        self.written_address(first).map(WrittenValue::Reference)
    }

    fn plain_text(&mut self) -> Result<String, Fault> {
        self.text_without_an_expression(Problem::ExpressionInAPlainText)
    }
}
