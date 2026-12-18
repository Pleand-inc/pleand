use super::Parser;
use crate::fault::{Expected, Fault, Problem};
use crate::snapshot::{WrittenAddress, WrittenField, WrittenThing, WrittenValue};
use crate::token::{Kind, Sign};
use crate::tree::{Name, Span};

const FIRST_WORD: &str = "snapshot";
const SECRET: &str = "secret";

impl Parser {
    pub(crate) fn first_line_of_a_snapshot(&mut self) -> Result<Span, Fault> {
        let is_the_word = self.is(&Kind::Name(FIRST_WORD.to_owned()));
        if !is_the_word {
            return Err(self.expected(Expected::FirstLineOfASnapshot));
        }
        self.advance();
        let start = self.start();
        if self.int().is_none() || self.start() != self.end_of_previous {
            return Err(self.expected(Expected::FirstLineOfASnapshot));
        }
        self.any_name(Expected::FirstLineOfASnapshot)?;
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
        let target = self.lower_name(Expected::Address)?;
        let address = self.written_address(target)?;
        let provider = self.lower_name(Expected::TypeWithItsProvider)?;
        self.expect(Sign::DoubleColon, Expected::TypeWithItsProvider)?;
        let ty = self.upper_name(Expected::TypeWithItsProvider)?;
        self.expect(Sign::OpenBrace, Expected::Sign(Sign::OpenBrace))?;
        let fields = self.entries(Sign::CloseBrace, Self::written_field)?;
        Ok(WrittenThing {
            address,
            provider,
            ty,
            fields,
        })
    }

    fn written_address(&mut self, target: Name) -> Result<WrittenAddress, Fault> {
        let start = target.span.start;
        self.expect(Sign::Point, Expected::Address)?;
        let name = self.lower_name(Expected::NameAfterPoint)?;
        Ok(WrittenAddress {
            target: target.text,
            name: name.text,
            span: self.span_from(start),
        })
    }

    fn written_field(&mut self) -> Result<WrittenField, Fault> {
        let name = self.lower_name(Expected::Name)?;
        self.expect(Sign::Colon, Expected::Sign(Sign::Colon))?;
        Ok(WrittenField {
            name: name.text,
            value: self.written_value()?,
        })
    }

    fn written_value(&mut self) -> Result<WrittenValue, Fault> {
        if let Some(number) = self.int() {
            return Ok(WrittenValue::Int(number));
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
