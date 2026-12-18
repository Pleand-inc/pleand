use pleand_names::{BuiltIn, BuiltInVariant, Meaning};
use pleand_syntax::{
    BinaryOperator, Expr, ExprKind, If, Match, Name, Span, TextPart, UnaryOperator,
};

use crate::compiler::Compiler;
use crate::decimal::Decimal;
use crate::declared::place_of_a_built_in;
use crate::instruction::{Arithmetic, Comparison, Instruction, Over};
use crate::patterns::names_of_a_pattern;
use crate::program::Function;
use crate::values::{Value, FAIL, IGNORE, NONE, REVERT, SOME};

fn instruction_of(operator: BinaryOperator) -> Instruction {
    match operator {
        BinaryOperator::And => Instruction::And(0),
        BinaryOperator::Or => Instruction::Or(0),
        BinaryOperator::Multiply => Instruction::Arithmetic(Arithmetic::Multiply),
        BinaryOperator::Add => Instruction::Arithmetic(Arithmetic::Add),
        BinaryOperator::Subtract => Instruction::Arithmetic(Arithmetic::Subtract),
        BinaryOperator::Equal => Instruction::Comparison(Comparison::Equal),
        BinaryOperator::NotEqual => Instruction::Comparison(Comparison::NotEqual),
        BinaryOperator::Less => Instruction::Comparison(Comparison::Less),
        BinaryOperator::LessOrEqual => Instruction::Comparison(Comparison::LessOrEqual),
        BinaryOperator::Greater => Instruction::Comparison(Comparison::Greater),
        BinaryOperator::GreaterOrEqual => Instruction::Comparison(Comparison::GreaterOrEqual),
    }
}

impl Compiler {
    pub(crate) fn expression(&mut self, expression: &Expr) {
        let span = expression.span;
        match &expression.kind {
            ExprKind::Int(number) => self.constant(Value::Int(*number), span),
            ExprKind::Decimal(written) => {
                let instruction = Decimal::read(written).map_or(
                    Instruction::Impossible("a `Decimal` of the text has too many digits"),
                    |number| Instruction::Constant(Value::Decimal(number)),
                );
                self.emit(instruction, span);
            }
            ExprKind::Bool(value) => self.constant(Value::Bool(*value), span),
            ExprKind::Text(parts) => self.text(parts, span),
            ExprKind::Path(path) => {
                let instruction = self.instruction_of_a_name(path.span.start);
                self.emit(instruction, span);
            }
            ExprKind::Record(record) => self.record(record, span),
            ExprKind::List(values) => {
                self.each(values);
                self.emit(Instruction::List(values.len()), span);
            }
            ExprKind::Tuple(values) => {
                self.each(values);
                self.emit(Instruction::Tuple(values.len()), span);
            }
            ExprKind::Call { callee, arguments } => {
                self.expression(callee);
                self.each(arguments);
                self.emit(Instruction::Call(arguments.len()), span);
            }
            ExprKind::Field { value, name } => {
                self.expression(value);
                let field = self.name_of_a_field(&name.text);
                self.emit(Instruction::Field(field), span);
            }
            ExprKind::Method {
                receiver,
                name,
                arguments,
            } => {
                self.expression(receiver);
                self.each(arguments);
                self.function_over_a_list(name, span);
            }
            ExprKind::Unary { operator, operand } => {
                self.expression(operand);
                self.emit(
                    match operator {
                        UnaryOperator::Not => Instruction::Not,
                        UnaryOperator::Negate => Instruction::Negate,
                    },
                    span,
                );
            }
            ExprKind::Binary {
                operator,
                left,
                right,
            } => {
                self.expression(left);
                let instruction = instruction_of(*operator);
                if matches!(operator, BinaryOperator::And | BinaryOperator::Or) {
                    let hole = self.emit(instruction, span);
                    self.expression(right);
                    self.land(hole);
                } else {
                    self.expression(right);
                    self.emit(instruction, span);
                }
            }
            ExprKind::Closure { parameters, body } => {
                let (function, captured) = self.closure(parameters, body);
                for at in &captured {
                    let instruction = self.local(*at);
                    self.emit(instruction, span);
                }
                let captured = captured.len();
                self.emit(Instruction::Function { function, captured }, span);
            }
            ExprKind::If(choice) => self.choice(choice, span),
            ExprKind::Match(cases) => self.cases(cases, span),
            ExprKind::Block(block) => self.block(block),
        }
    }

    fn constant(&mut self, value: Value, span: Span) {
        self.emit(Instruction::Constant(value), span);
    }

    fn each(&mut self, expressions: &[Expr]) {
        for expression in expressions {
            self.expression(expression);
        }
    }

    fn text(&mut self, parts: &[TextPart], span: Span) {
        if let [] | [TextPart::Chars(_)] = parts {
            let text = parts
                .iter()
                .map(|part| match part {
                    TextPart::Chars(chars) => chars.as_str(),
                    TextPart::Expression(_) => "",
                })
                .collect::<String>();
            let instruction = self.constant_text(&text);
            self.emit(instruction, span);
            return;
        }
        for part in parts {
            match part {
                TextPart::Chars(chars) => {
                    let instruction = self.constant_text(chars);
                    self.emit(instruction, span);
                }
                TextPart::Expression(expression) => self.expression(expression),
            }
        }
        self.emit(Instruction::Text(parts.len()), span);
    }

    pub(crate) fn variant_of(&self, meaning: Meaning) -> Option<usize> {
        match meaning {
            Meaning::BuiltIn(BuiltIn::Variant(variant)) => Some(match variant {
                BuiltInVariant::Some => SOME,
                BuiltInVariant::None => NONE,
                BuiltInVariant::Fail => FAIL,
                BuiltInVariant::Revert => REVERT,
                BuiltInVariant::Ignore => IGNORE,
            }),
            Meaning::Variant {
                file,
                enumeration,
                name,
            } => self.variants.get(&(file, enumeration, name)).copied(),
            Meaning::BuiltIn(BuiltIn::Type(_) | BuiltIn::Function(_))
            | Meaning::Item { .. }
            | Meaning::TypeOfAProvider { .. }
            | Meaning::Parameter { .. }
            | Meaning::Line { .. }
            | Meaning::NameOfAPattern { .. } => None,
        }
    }

    pub(crate) fn instruction_of_a_name(&mut self, at: usize) -> Instruction {
        let found = match self.meaning(at) {
            Some(
                Meaning::Parameter { at } | Meaning::Line { at } | Meaning::NameOfAPattern { at },
            ) => Some(self.local(at)),
            Some(Meaning::Item { file, name }) => self.declared.get(&(file, name)).copied(),
            Some(Meaning::BuiltIn(BuiltIn::Function(function))) => place_of_a_built_in(function)
                .map(|function| Instruction::Constant(Value::Function { function, start: 0 })),
            Some(meaning @ (Meaning::BuiltIn(BuiltIn::Variant(_)) | Meaning::Variant { .. })) => {
                self.variant_of(meaning)
                    .map(|variant| self.value_of_a_variant(variant))
            }
            Some(Meaning::BuiltIn(BuiltIn::Type(_)) | Meaning::TypeOfAProvider { .. }) | None => {
                None
            }
        };
        found.unwrap_or(Instruction::Impossible("a name stands for no value"))
    }

    fn value_of_a_variant(&self, variant: usize) -> Instruction {
        Instruction::Constant(self.makers.get(&variant).map_or(
            Value::Variant { variant, start: 0 },
            |maker| Value::Function {
                function: *maker,
                start: 0,
            },
        ))
    }

    fn closure(&mut self, parameters: &[Name], body: &Expr) -> (usize, Vec<usize>) {
        let (start, captured) = self.body(parameters, |compiler| {
            compiler.expression(body);
            compiler.emit(Instruction::Return, body.span);
        });
        (self.add_function(Function::Written(start)), captured)
    }

    fn choice(&mut self, choice: &If, span: Span) {
        self.expression(&choice.condition);
        let to_the_other_side = self.emit(Instruction::Unless(0), span);
        let depth = self.depth();
        self.block(&choice.then);
        let to_the_end = self.emit(Instruction::Skip(0), span);
        self.land(to_the_other_side);
        self.set_depth(depth);
        self.expression(&choice.otherwise);
        self.land(to_the_end);
    }

    fn cases(&mut self, cases: &Match, span: Span) {
        self.expression(&cases.value);
        let depth = self.depth();
        let mut ends = Vec::new();
        for case in &cases.cases {
            let pattern = self.pattern(&case.pattern);
            let to_the_next = self.emit(Instruction::Fits { pattern, skip: 0 }, case.pattern.span);
            let names = names_of_a_pattern(&case.pattern);
            for (place, at) in names.iter().enumerate() {
                self.give_a_name(*at, depth + place);
            }
            self.set_depth(depth + names.len());
            self.expression(&case.value);
            self.emit(Instruction::DropBelow(names.len() + 1), case.value.span);
            ends.push(self.emit(Instruction::Skip(0), span));
            self.land(to_the_next);
            self.set_depth(depth);
        }
        self.emit(Instruction::Impossible("no case of a `match` fits"), span);
        self.set_depth(depth);
        for end in ends {
            self.land(end);
        }
    }

    fn function_over_a_list(&mut self, name: &Name, span: Span) {
        match name.text.as_str() {
            "map" => self.over(Over::Map, span),
            "filter" => self.over(Over::Filter, span),
            "flat_map" => self.over(Over::FlatMap, span),
            "fold" => self.over(Over::Fold, span),
            "zip" => {
                self.emit(Instruction::Zip, span);
            }
            "contains" => {
                self.emit(Instruction::Contains, span);
            }
            "len" => {
                self.emit(Instruction::Length, span);
            }
            _ => {
                self.emit(Instruction::Impossible("a list has no such function"), span);
            }
        }
    }

    fn over(&mut self, over: Over, span: Span) {
        self.emit(Instruction::Begin(over), span);
        let next = self.next_place();
        let to_the_end = self.emit(Instruction::Next { over, skip: 0 }, span);
        self.emit(Instruction::Keep(over), span);
        let back = self.next_place() + 1 - next;
        self.emit(Instruction::Back(back), span);
        self.land(to_the_end);
    }
}
