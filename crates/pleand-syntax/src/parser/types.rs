use super::Parser;
use crate::fault::{Expected, Fault, Problem};
use crate::token::{Keyword, Sign};
use crate::tree::{Type, TypeKind};

impl Parser {
    pub(super) fn ty(&mut self) -> Result<Type, Fault> {
        self.nested(Self::type_form)
    }

    fn type_form(&mut self) -> Result<Type, Fault> {
        let start = self.start();
        let kind = if self.eat_keyword(Keyword::Fn) {
            self.expect(Sign::OpenParen, Expected::Sign(Sign::OpenParen))?;
            let parameters = self.entries(Sign::CloseParen, Self::ty)?;
            self.expect(Sign::Arrow, Expected::ResultType)?;
            TypeKind::Function {
                parameters,
                result: Box::new(self.ty()?),
            }
        } else if self.eat(Sign::OpenParen) {
            let types = self.entries(Sign::CloseParen, Self::ty)?;
            if types.len() < 2 {
                return Err(Fault::at(Problem::ShortTupleOfTypes, self.span_from(start)));
            }
            TypeKind::Tuple(types)
        } else {
            let first = self.any_name(Expected::Type)?;
            let path = self.path(first)?;
            let arguments = if self.eat(Sign::Less) {
                self.one_or_more(Sign::Greater, Self::ty)?
            } else {
                Vec::new()
            };
            TypeKind::Named { path, arguments }
        };
        Ok(Type {
            kind,
            span: self.span_from(start),
        })
    }
}
