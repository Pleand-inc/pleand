use std::collections::BTreeSet;
use std::mem;

use pleand_names::Meaning;
use pleand_syntax::{Block, Expr, ExprKind, Function, Match, Record, Span, TextPart};

use crate::checker::Checker;
use crate::fault::Problem;
use crate::parts::{parameter_of_the_values, Stands};

pub(crate) struct Call {
    span: Span,
    parameters_with_a_part: BTreeSet<usize>,
}

impl Checker {
    pub(crate) fn function(&mut self, function: &Function) {
        self.function.clone_from(&function.name.text);
        self.stands = function
            .parameters
            .iter()
            .enumerate()
            .map(|(parameter, declared)| {
                let stands = Stands {
                    parameter,
                    for_a_part: false,
                };
                (declared.name.span.start, stands)
            })
            .collect();
        self.block(&function.body);
        self.end_of_the_function();
    }

    fn end_of_the_function(&mut self) {
        let calls = mem::take(&mut self.calls);
        let without_a_part: Vec<Span> = calls
            .iter()
            .filter(|call| call.parameters_with_a_part.is_empty())
            .map(|call| call.span)
            .collect();
        if without_a_part.is_empty() {
            self.one_parameter_for_all(calls);
        }
        for span in without_a_part {
            self.fault(Problem::NoPart(self.function.clone()), span);
        }
    }

    fn one_parameter_for_all(&mut self, calls: Vec<Call>) {
        let mut left: Option<BTreeSet<usize>> = None;
        for call in calls {
            let with_a_part = call.parameters_with_a_part;
            let in_each = match left {
                None => with_a_part,
                Some(left) => &left & &with_a_part,
            };
            if in_each.is_empty() {
                let problem = Problem::PartsOfDifferentParameters(self.function.clone());
                self.fault(problem, call.span);
                return;
            }
            left = Some(in_each);
        }
    }

    fn names_the_function(&self, value: &Expr) -> bool {
        let ExprKind::Path(path) = &value.kind else {
            return false;
        };
        match self.meaning(path.span.start) {
            Some(Meaning::Item { file, name }) => *file == self.file && *name == self.function,
            Some(
                Meaning::BuiltIn(_)
                | Meaning::TypeOfAProvider { .. }
                | Meaning::Variant { .. }
                | Meaning::Parameter { .. }
                | Meaning::Line { .. }
                | Meaning::NameOfAPattern { .. },
            )
            | None => false,
        }
    }

    fn call_of_the_function(&mut self, span: Span, arguments: &[Expr]) {
        let parameters_with_a_part = arguments
            .iter()
            .enumerate()
            .filter(|(parameter, argument)| {
                self.stands_for(argument)
                    .is_some_and(|stands| stands.for_a_part && stands.parameter == *parameter)
            })
            .map(|(parameter, _)| parameter)
            .collect();
        self.calls.push(Call {
            span,
            parameters_with_a_part,
        });
    }

    fn block(&mut self, block: &Block) {
        for line in &block.lines {
            self.expression(&line.value);
            if let Some(stands) = self.stands_for(&line.value) {
                self.stands.insert(line.name.span.start, stands);
            }
        }
        self.expression(&block.value);
    }

    fn expressions(&mut self, values: &[Expr]) {
        for value in values {
            self.expression(value);
        }
    }

    fn expression(&mut self, value: &Expr) {
        match &value.kind {
            ExprKind::Path(_) => {
                if self.names_the_function(value) {
                    self.fault(Problem::NameNotCalled(self.function.clone()), value.span);
                }
            }
            ExprKind::Call { callee, arguments } => {
                if self.names_the_function(callee) {
                    self.call_of_the_function(value.span, arguments);
                } else {
                    self.expression(callee);
                }
                self.expressions(arguments);
            }
            ExprKind::Method {
                receiver,
                name,
                arguments,
            } => {
                self.expression(receiver);
                if let Some(stands) = self.stands_for(receiver) {
                    if let Some(at) = parameter_of_the_values(&name.text, arguments) {
                        self.stands.insert(at, stands.part());
                    }
                }
                self.expressions(arguments);
            }
            ExprKind::Text(parts) => {
                for part in parts {
                    if let TextPart::Expression(value) = part {
                        self.expression(value);
                    }
                }
            }
            ExprKind::Record(record) => self.record(record),
            ExprKind::List(values) | ExprKind::Tuple(values) => self.expressions(values),
            ExprKind::Field { value, .. } => self.expression(value),
            ExprKind::Unary { operand, .. } => self.expression(operand),
            ExprKind::Binary { left, right, .. } => {
                self.expression(left);
                self.expression(right);
            }
            ExprKind::Closure { body, .. } => self.expression(body),
            ExprKind::If(choice) => {
                self.expression(&choice.condition);
                self.block(&choice.then);
                self.expression(&choice.otherwise);
            }
            ExprKind::Match(choice) => self.choice(choice),
            ExprKind::Block(block) => self.block(block),
            ExprKind::Int(_) | ExprKind::Decimal(_) | ExprKind::Bool(_) => {}
        }
    }

    fn record(&mut self, record: &Record) {
        for field in &record.fields {
            self.expression(&field.value);
        }
        if let Some(base) = &record.base {
            self.expression(base);
        }
    }

    fn choice(&mut self, choice: &Match) {
        self.expression(&choice.value);
        for case in &choice.cases {
            self.pattern_over(&case.pattern, &choice.value);
            self.expression(&case.value);
        }
    }
}
