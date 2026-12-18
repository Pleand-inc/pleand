use super::{lower, Parser};
use crate::fault::{Expected, Fault, Problem};
use crate::token::{Keyword, Kind, Sign};
use crate::tree::{
    Entry, EntryKind, Enum, Environment, Field, Function, Item, Let, Manage, Name, NamedValue,
    Parameter, Path, Span, Struct, Type, Use, Variant,
};

fn path_of(names: Vec<Name>) -> Path {
    let start = names.first().map_or(0, |name| name.span.start);
    let end = names.last().map_or(start, |name| name.span.end);
    Path {
        names,
        span: Span { start, end },
    }
}

impl Parser {
    pub(super) fn item(&mut self) -> Result<Item, Fault> {
        let Some(keyword) = self.keyword() else {
            return Err(self.fault(Problem::NotAnItem));
        };
        match keyword {
            Keyword::Use => self.use_item().map(Item::Use),
            Keyword::Let => self.binding().map(Item::Let),
            Keyword::Fn => self.function().map(Item::Function),
            Keyword::Struct => self.struct_item().map(Item::Struct),
            Keyword::Enum => self.enum_item().map(Item::Enum),
            Keyword::Manage => self.manage().map(Item::Manage),
            Keyword::Environment => self.environment().map(Item::Environment),
            Keyword::Match | Keyword::If | Keyword::Else | Keyword::True | Keyword::False => {
                Err(self.fault(Problem::NotAnItem))
            }
        }
    }

    fn use_item(&mut self) -> Result<Use, Fault> {
        let start = self.advance().start;
        let mut module = Vec::new();
        loop {
            let name = self.any_name(Expected::Name)?;
            if !self.is_sign(Sign::DoubleColon) {
                if module.is_empty() {
                    return Err(Fault::at(Problem::UseOfAModule, name.span));
                }
                return Ok(Use {
                    module: path_of(module),
                    names: vec![name],
                    span: self.span_from(start),
                });
            }
            module.push(lower(name)?);
            self.advance();
            if self.eat(Sign::OpenBrace) {
                let names =
                    self.one_or_more(Sign::CloseBrace, |parser| parser.any_name(Expected::Name))?;
                return Ok(Use {
                    module: path_of(module),
                    names,
                    span: self.span_from(start),
                });
            }
        }
    }

    pub(super) fn binding(&mut self) -> Result<Let, Fault> {
        let start = self.advance().start;
        let name = self.lower_name(Expected::Name)?;
        let ty = if self.eat(Sign::Colon) {
            Some(self.ty()?)
        } else {
            None
        };
        self.expect(Sign::Equals, Expected::Sign(Sign::Equals))?;
        let value = self.expression()?;
        Ok(Let {
            name,
            ty,
            value,
            span: self.span_from(start),
        })
    }

    fn name_and_type(&mut self) -> Result<(Name, Type, Span), Fault> {
        let name = self.lower_name(Expected::Name)?;
        self.expect(Sign::Colon, Expected::ColonAndType)?;
        let ty = self.ty()?;
        let span = self.span_from(name.span.start);
        Ok((name, ty, span))
    }

    fn function(&mut self) -> Result<Function, Fault> {
        let start = self.advance().start;
        let name = self.lower_name(Expected::Name)?;
        self.expect(Sign::OpenParen, Expected::Sign(Sign::OpenParen))?;
        let parameters = self.entries(Sign::CloseParen, |parser| {
            let (name, ty, span) = parser.name_and_type()?;
            Ok(Parameter { name, ty, span })
        })?;
        self.expect(Sign::Arrow, Expected::ResultType)?;
        let result = self.ty()?;
        let body = self.block()?;
        Ok(Function {
            name,
            parameters,
            result,
            body,
            span: self.span_from(start),
        })
    }

    fn struct_item(&mut self) -> Result<Struct, Fault> {
        let start = self.advance().start;
        let name = self.upper_name(Expected::Name)?;
        self.expect(Sign::OpenBrace, Expected::Sign(Sign::OpenBrace))?;
        let fields = self.entries(Sign::CloseBrace, |parser| {
            let (name, ty, span) = parser.name_and_type()?;
            Ok(Field { name, ty, span })
        })?;
        Ok(Struct {
            name,
            fields,
            span: self.span_from(start),
        })
    }

    fn enum_item(&mut self) -> Result<Enum, Fault> {
        let start = self.advance().start;
        let name = self.upper_name(Expected::Name)?;
        self.expect(Sign::OpenBrace, Expected::Sign(Sign::OpenBrace))?;
        let variants = self.one_or_more(Sign::CloseBrace, Self::variant)?;
        Ok(Enum {
            name,
            variants,
            span: self.span_from(start),
        })
    }

    fn variant(&mut self) -> Result<Variant, Fault> {
        let name = self.upper_name(Expected::Variant)?;
        let types = if self.eat(Sign::OpenParen) {
            self.one_or_more(Sign::CloseParen, Self::ty)?
        } else {
            Vec::new()
        };
        let span = self.span_from(name.span.start);
        Ok(Variant { name, types, span })
    }

    fn manage(&mut self) -> Result<Manage, Fault> {
        let start = self.advance().start;
        let target = self.lower_name(Expected::NameOfATarget)?;
        self.expect(Sign::OpenBrace, Expected::Sign(Sign::OpenBrace))?;
        let entries = self.entries(Sign::CloseBrace, Self::entry)?;
        Ok(Manage {
            target,
            entries,
            span: self.span_from(start),
        })
    }

    fn entry(&mut self) -> Result<Entry, Fault> {
        let start = self.start();
        let kind = if self.eat(Sign::TwoPoints) {
            EntryKind::Spread(self.expression()?)
        } else {
            let name = self.lower_name(Expected::Name)?;
            if self.eat(Sign::Colon) {
                EntryKind::Named(self.value_of(name)?)
            } else {
                EntryKind::Alone(name)
            }
        };
        Ok(Entry {
            kind,
            span: self.span_from(start),
        })
    }

    fn environment(&mut self) -> Result<Environment, Fault> {
        let start = self.advance().start;
        let name = self.lower_name(Expected::Name)?;
        self.expect(Sign::OpenBrace, Expected::Sign(Sign::OpenBrace))?;
        let entries = self.entries(Sign::CloseBrace, Self::named_value)?;
        Ok(Environment {
            name,
            entries,
            span: self.span_from(start),
        })
    }

    pub(super) fn named_value(&mut self) -> Result<NamedValue, Fault> {
        let name = self.lower_name(Expected::Name)?;
        self.expect(Sign::Colon, Expected::Sign(Sign::Colon))?;
        self.value_of(name)
    }

    fn value_of(&mut self, name: Name) -> Result<NamedValue, Fault> {
        let value = self.expression()?;
        let span = self.span_from(name.span.start);
        Ok(NamedValue { name, value, span })
    }

    pub(super) fn is_let(&self) -> bool {
        self.is(&Kind::Keyword(Keyword::Let))
    }
}
