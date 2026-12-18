use super::Parser;
use crate::fault::{Expected, Fault, Problem};
use crate::token::{Keyword, Kind, Sign};
use crate::tree::{
    BinaryOperator, Block, Case, Expr, ExprKind, If, Match, Path, Record, Span, TextPart,
    UnaryOperator,
};

const LOOSEST: u8 = 1;
const COMPARISON: u8 = 3;

fn level(operator: BinaryOperator) -> u8 {
    match operator {
        BinaryOperator::Or => 1,
        BinaryOperator::And => 2,
        BinaryOperator::Equal
        | BinaryOperator::NotEqual
        | BinaryOperator::Less
        | BinaryOperator::LessOrEqual
        | BinaryOperator::Greater
        | BinaryOperator::GreaterOrEqual => COMPARISON,
        BinaryOperator::Add | BinaryOperator::Subtract => 4,
        BinaryOperator::Multiply => 5,
    }
}

fn is_comparison(operator: BinaryOperator) -> bool {
    level(operator) == COMPARISON
}

fn binary_operator(sign: Sign) -> Option<BinaryOperator> {
    match sign {
        Sign::Star => Some(BinaryOperator::Multiply),
        Sign::Plus => Some(BinaryOperator::Add),
        Sign::Minus => Some(BinaryOperator::Subtract),
        Sign::DoubleEquals => Some(BinaryOperator::Equal),
        Sign::NotEquals => Some(BinaryOperator::NotEqual),
        Sign::Less => Some(BinaryOperator::Less),
        Sign::LessOrEqual => Some(BinaryOperator::LessOrEqual),
        Sign::Greater => Some(BinaryOperator::Greater),
        Sign::GreaterOrEqual => Some(BinaryOperator::GreaterOrEqual),
        Sign::And => Some(BinaryOperator::And),
        Sign::Or => Some(BinaryOperator::Or),
        Sign::OpenParen
        | Sign::CloseParen
        | Sign::OpenBracket
        | Sign::CloseBracket
        | Sign::OpenBrace
        | Sign::CloseBrace
        | Sign::Equals
        | Sign::Not
        | Sign::Pipe
        | Sign::Comma
        | Sign::Colon
        | Sign::DoubleColon
        | Sign::Semicolon
        | Sign::Point
        | Sign::TwoPoints
        | Sign::Arrow
        | Sign::FatArrow => None,
    }
}

fn unary_operator(sign: Sign) -> Option<UnaryOperator> {
    match sign {
        Sign::Not => Some(UnaryOperator::Not),
        Sign::Minus => Some(UnaryOperator::Negate),
        Sign::OpenParen
        | Sign::CloseParen
        | Sign::OpenBracket
        | Sign::CloseBracket
        | Sign::OpenBrace
        | Sign::CloseBrace
        | Sign::Less
        | Sign::Greater
        | Sign::LessOrEqual
        | Sign::GreaterOrEqual
        | Sign::Equals
        | Sign::DoubleEquals
        | Sign::NotEquals
        | Sign::Plus
        | Sign::Star
        | Sign::And
        | Sign::Or
        | Sign::Pipe
        | Sign::Comma
        | Sign::Colon
        | Sign::DoubleColon
        | Sign::Semicolon
        | Sign::Point
        | Sign::TwoPoints
        | Sign::Arrow
        | Sign::FatArrow => None,
    }
}

fn block_expression(block: Block) -> Expr {
    Expr {
        span: block.span,
        kind: ExprKind::Block(Box::new(block)),
    }
}

impl Parser {
    pub(super) fn expression(&mut self) -> Result<Expr, Fault> {
        self.nested(|parser| parser.binary(LOOSEST))
    }

    fn binary_operator(&self) -> Option<BinaryOperator> {
        self.sign().and_then(binary_operator)
    }

    fn binary(&mut self, loosest: u8) -> Result<Expr, Fault> {
        self.row(|parser| parser.operators(loosest))
    }

    fn operators(&mut self, loosest: u8) -> Result<Expr, Fault> {
        let mut left = self.unary()?;
        while let Some(operator) = self
            .binary_operator()
            .filter(|operator| level(*operator) >= loosest)
        {
            self.next_part_of_the_row()?;
            self.advance();
            let right = self.nested(|parser| parser.binary(level(operator) + 1))?;
            if is_comparison(operator) && self.binary_operator().is_some_and(is_comparison) {
                return Err(self.fault(Problem::TwoComparisons));
            }
            left = Expr {
                span: Span {
                    start: left.span.start,
                    end: right.span.end,
                },
                kind: ExprKind::Binary {
                    operator,
                    left: Box::new(left),
                    right: Box::new(right),
                },
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, Fault> {
        let Some(operator) = self.sign().and_then(unary_operator) else {
            return self.postfix();
        };
        let start = self.advance().start;
        let operand = self.nested(Self::unary)?;
        Ok(Expr {
            span: self.span_from(start),
            kind: ExprKind::Unary {
                operator,
                operand: Box::new(operand),
            },
        })
    }

    fn postfix(&mut self) -> Result<Expr, Fault> {
        let mut value = self.primary()?;
        while self.is_sign(Sign::OpenParen) || self.is_sign(Sign::Point) {
            self.next_part_of_the_row()?;
            value = self.part_after(value)?;
        }
        Ok(value)
    }

    fn part_after(&mut self, value: Expr) -> Result<Expr, Fault> {
        let start = value.span.start;
        let kind = if self.eat(Sign::OpenParen) {
            ExprKind::Call {
                callee: Box::new(value),
                arguments: self.entries(Sign::CloseParen, Self::expression)?,
            }
        } else {
            self.advance();
            let name = self.lower_name(Expected::NameAfterPoint)?;
            if self.eat(Sign::OpenParen) {
                ExprKind::Method {
                    receiver: Box::new(value),
                    name,
                    arguments: self.entries(Sign::CloseParen, Self::expression)?,
                }
            } else {
                ExprKind::Field {
                    value: Box::new(value),
                    name,
                }
            }
        };
        Ok(Expr {
            kind,
            span: self.span_from(start),
        })
    }

    fn literal(&mut self, kind: ExprKind) -> Expr {
        let span = self.advance();
        Expr { kind, span }
    }

    fn primary(&mut self) -> Result<Expr, Fault> {
        match self.kind().clone() {
            Kind::Name(_) => self.path_value(),
            Kind::Int(value) => Ok(self.literal(ExprKind::Int(value))),
            Kind::Decimal(digits) => Ok(self.literal(ExprKind::Decimal(digits))),
            Kind::Keyword(keyword) => self.primary_of_keyword(keyword),
            Kind::Sign(sign) => self.primary_of_sign(sign),
            Kind::TextOpen => self.text(),
            Kind::TextChars(_)
            | Kind::InterpolationOpen
            | Kind::InterpolationClose
            | Kind::TextClose
            | Kind::End
            | Kind::Fault(_) => Err(self.expected(Expected::Expression)),
        }
    }

    fn primary_of_keyword(&mut self, keyword: Keyword) -> Result<Expr, Fault> {
        match keyword {
            Keyword::True => Ok(self.literal(ExprKind::Bool(true))),
            Keyword::False => Ok(self.literal(ExprKind::Bool(false))),
            Keyword::If => self.if_expression(),
            Keyword::Match => self.match_expression(),
            Keyword::Use
            | Keyword::Let
            | Keyword::Fn
            | Keyword::Struct
            | Keyword::Enum
            | Keyword::Else
            | Keyword::Manage
            | Keyword::Environment => Err(self.expected(Expected::Expression)),
        }
    }

    fn primary_of_sign(&mut self, sign: Sign) -> Result<Expr, Fault> {
        match sign {
            Sign::OpenParen => self.group(),
            Sign::OpenBracket => self.list(),
            Sign::OpenBrace => self.block().map(block_expression),
            Sign::Pipe => self.closure(),
            Sign::CloseParen
            | Sign::CloseBracket
            | Sign::CloseBrace
            | Sign::Less
            | Sign::Greater
            | Sign::LessOrEqual
            | Sign::GreaterOrEqual
            | Sign::Equals
            | Sign::DoubleEquals
            | Sign::NotEquals
            | Sign::Not
            | Sign::Plus
            | Sign::Minus
            | Sign::Star
            | Sign::And
            | Sign::Or
            | Sign::Comma
            | Sign::Colon
            | Sign::DoubleColon
            | Sign::Semicolon
            | Sign::Point
            | Sign::TwoPoints
            | Sign::Arrow
            | Sign::FatArrow => Err(self.expected(Expected::Expression)),
        }
    }

    fn path_value(&mut self) -> Result<Expr, Fault> {
        let first = self.any_name(Expected::Expression)?;
        let path = self.path(first)?;
        if self.records && self.is_sign(Sign::OpenBrace) {
            return self.record(path);
        }
        Ok(Expr {
            span: path.span,
            kind: ExprKind::Path(path),
        })
    }

    fn record(&mut self, ty: Path) -> Result<Expr, Fault> {
        let start = ty.span.start;
        self.advance();
        let mut base = None;
        let fields = self.entries(Sign::CloseBrace, |parser| {
            if base.is_some() {
                return Err(parser.fault(Problem::AfterTheLastEntry));
            }
            if parser.eat(Sign::TwoPoints) {
                base = Some(parser.expression()?);
                return Ok(None);
            }
            parser.named_value().map(Some)
        })?;
        Ok(Expr {
            kind: ExprKind::Record(Box::new(Record {
                ty,
                fields: fields.into_iter().flatten().collect(),
                base,
            })),
            span: self.span_from(start),
        })
    }

    fn group(&mut self) -> Result<Expr, Fault> {
        let start = self.advance().start;
        self.with_records(true, |parser| {
            let first = parser.expression()?;
            if parser.eat(Sign::Comma) {
                let mut values = vec![first];
                values.extend(parser.one_or_more(Sign::CloseParen, Self::expression)?);
                return Ok(Expr {
                    kind: ExprKind::Tuple(values),
                    span: parser.span_from(start),
                });
            }
            parser.expect(Sign::CloseParen, Expected::CommaOr(Sign::CloseParen))?;
            Ok(Expr {
                kind: first.kind,
                span: parser.span_from(start),
            })
        })
    }

    fn list(&mut self) -> Result<Expr, Fault> {
        let start = self.advance().start;
        let values = self.entries(Sign::CloseBracket, Self::expression)?;
        Ok(Expr {
            kind: ExprKind::List(values),
            span: self.span_from(start),
        })
    }

    fn closure(&mut self) -> Result<Expr, Fault> {
        let start = self.advance().start;
        let parameters =
            self.one_or_more(Sign::Pipe, |parser| parser.lower_name(Expected::Name))?;
        let body = self.expression()?;
        Ok(Expr {
            kind: ExprKind::Closure {
                parameters,
                body: Box::new(body),
            },
            span: self.span_from(start),
        })
    }

    pub(super) fn block(&mut self) -> Result<Block, Fault> {
        let start = self.expect(Sign::OpenBrace, Expected::Block)?.start;
        self.with_records(true, |parser| {
            let mut lines = Vec::new();
            while parser.is_let() {
                lines.push(parser.binding()?);
                parser.expect(Sign::Semicolon, Expected::Sign(Sign::Semicolon))?;
            }
            let value = parser.expression()?;
            parser.expect(Sign::CloseBrace, Expected::Sign(Sign::CloseBrace))?;
            Ok(Block {
                lines,
                value,
                span: parser.span_from(start),
            })
        })
    }

    fn if_expression(&mut self) -> Result<Expr, Fault> {
        let start = self.advance().start;
        let condition = self.with_records(false, Self::expression)?;
        let then = self.block()?;
        if !self.eat_keyword(Keyword::Else) {
            return Err(self.expected(Expected::Else));
        }
        let otherwise = if self.is(&Kind::Keyword(Keyword::If)) {
            self.nested(Self::if_expression)?
        } else if self.is_sign(Sign::OpenBrace) {
            self.nested(|parser| parser.block().map(block_expression))?
        } else {
            return Err(self.expected(Expected::BlockOrIf));
        };
        Ok(Expr {
            kind: ExprKind::If(Box::new(If {
                condition,
                then,
                otherwise,
            })),
            span: self.span_from(start),
        })
    }

    fn match_expression(&mut self) -> Result<Expr, Fault> {
        let start = self.advance().start;
        let value = self.with_records(false, Self::expression)?;
        self.expect(Sign::OpenBrace, Expected::Sign(Sign::OpenBrace))?;
        let cases = self.one_or_more(Sign::CloseBrace, Self::case)?;
        Ok(Expr {
            kind: ExprKind::Match(Box::new(Match { value, cases })),
            span: self.span_from(start),
        })
    }

    fn case(&mut self) -> Result<Case, Fault> {
        let start = self.start();
        let pattern = self.pattern()?;
        self.expect(Sign::FatArrow, Expected::Sign(Sign::FatArrow))?;
        let value = self.expression()?;
        Ok(Case {
            pattern,
            value,
            span: self.span_from(start),
        })
    }

    fn text(&mut self) -> Result<Expr, Fault> {
        let start = self.advance().start;
        let mut parts = Vec::new();
        loop {
            if let Some(chars) = self.text_chars() {
                parts.push(TextPart::Chars(chars));
            } else if self.is(&Kind::InterpolationOpen) {
                self.advance();
                let value = self.with_records(true, Self::expression)?;
                if !self.is(&Kind::InterpolationClose) {
                    return Err(self.expected(Expected::Sign(Sign::CloseBrace)));
                }
                self.advance();
                parts.push(TextPart::Expression(value));
            } else {
                self.close_of_text()?;
                return Ok(Expr {
                    kind: ExprKind::Text(parts),
                    span: self.span_from(start),
                });
            }
        }
    }

    pub(super) fn text_chars(&mut self) -> Option<String> {
        if let Kind::TextChars(chars) = self.kind() {
            let chars = chars.clone();
            self.advance();
            Some(chars)
        } else {
            None
        }
    }

    pub(super) fn close_of_text(&mut self) -> Result<(), Fault> {
        if self.is(&Kind::TextClose) {
            self.advance();
            Ok(())
        } else {
            Err(self.fault(Problem::TextNotClosed))
        }
    }
}
