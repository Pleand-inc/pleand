use std::collections::HashMap;

use pleand_syntax::{
    Block, EntryKind, Expr, ExprKind, File, Function, Item, Manage, Name, Pattern, PatternKind,
    Record, Span, TextPart, Type, TypeKind,
};

use crate::checker::{Checker, Local};
use crate::meaning::Meaning;

fn local(name: &Name, meaning: Meaning) -> Local {
    Local {
        name: name.clone(),
        meaning,
    }
}

fn entry_names(manage: &Manage) -> Vec<&Name> {
    manage
        .entries
        .iter()
        .filter_map(|entry| match &entry.kind {
            EntryKind::Alone(name) => Some(name),
            EntryKind::Named(named) => Some(&named.name),
            EntryKind::Spread(_) => None,
        })
        .collect()
}

impl Checker {
    pub(crate) fn distinct(&mut self, names: &[&Name]) {
        let mut seen: HashMap<&str, Span> = HashMap::new();
        for name in names {
            if let Some(earlier) = seen.get(name.text.as_str()) {
                let earlier = earlier.start;
                self.repeat(name, earlier);
            } else {
                seen.insert(&name.text, name.span);
            }
        }
    }

    pub(crate) fn items(&mut self, tree: &File) {
        let mut targets = Vec::new();
        let mut environments = Vec::new();
        for item in &tree.items {
            match item {
                Item::Use(_) => {}
                Item::Let(line) => {
                    self.current = Some(line.name.text.clone());
                    if let Some(ty) = &line.ty {
                        self.ty(ty);
                    }
                    self.expression(&line.value);
                    self.current = None;
                }
                Item::Function(function) => {
                    self.current = Some(function.name.text.clone());
                    self.function(function);
                    self.current = None;
                }
                Item::Struct(record) => {
                    for field in &record.fields {
                        self.ty(&field.ty);
                    }
                    let names: Vec<&Name> = record.fields.iter().map(|field| &field.name).collect();
                    self.distinct(&names);
                }
                Item::Enum(enumeration) => {
                    for variant in &enumeration.variants {
                        for ty in &variant.types {
                            self.ty(ty);
                        }
                    }
                    let names: Vec<&Name> = enumeration
                        .variants
                        .iter()
                        .map(|variant| &variant.name)
                        .collect();
                    self.distinct(&names);
                }
                Item::Manage(manage) => {
                    targets.push(&manage.target);
                    self.manage(manage);
                }
                Item::Environment(environment) => {
                    environments.push(&environment.name);
                    for entry in &environment.entries {
                        self.expression(&entry.value);
                    }
                    let names: Vec<&Name> = environment
                        .entries
                        .iter()
                        .map(|entry| &entry.name)
                        .collect();
                    self.distinct(&names);
                }
            }
        }
        self.distinct(&targets);
        self.distinct(&environments);
    }

    fn manage(&mut self, manage: &Manage) {
        for entry in &manage.entries {
            match &entry.kind {
                EntryKind::Alone(name) => self.value_name(name),
                EntryKind::Named(named) => self.expression(&named.value),
                EntryKind::Spread(value) => self.expression(value),
            }
        }
        self.distinct(&entry_names(manage));
    }

    fn function(&mut self, function: &Function) {
        let mark = self.locals.len();
        for parameter in &function.parameters {
            self.ty(&parameter.ty);
            self.declare(local(
                &parameter.name,
                Meaning::Parameter {
                    at: parameter.name.span.start,
                },
            ));
        }
        self.ty(&function.result);
        self.block(&function.body);
        self.locals.truncate(mark);
    }

    fn block(&mut self, block: &Block) {
        let mark = self.locals.len();
        for line in &block.lines {
            if let Some(ty) = &line.ty {
                self.ty(ty);
            }
            self.expression(&line.value);
            self.declare(local(
                &line.name,
                Meaning::Line {
                    at: line.name.span.start,
                },
            ));
        }
        self.expression(&block.value);
        self.locals.truncate(mark);
    }

    fn ty(&mut self, ty: &Type) {
        match &ty.kind {
            TypeKind::Named { path, arguments } => {
                self.type_path(path);
                for argument in arguments {
                    self.ty(argument);
                }
            }
            TypeKind::Tuple(types) => {
                for ty in types {
                    self.ty(ty);
                }
            }
            TypeKind::Function { parameters, result } => {
                for parameter in parameters {
                    self.ty(parameter);
                }
                self.ty(result);
            }
        }
    }

    fn expression(&mut self, value: &Expr) {
        let mut later: Vec<&Expr> = Vec::new();
        let mut current = value;
        loop {
            current = match &current.kind {
                ExprKind::Binary { left, right, .. } => {
                    later.push(right);
                    left
                }
                ExprKind::Call { callee, arguments } => {
                    later.extend(arguments.iter().rev());
                    callee
                }
                ExprKind::Method {
                    receiver,
                    arguments,
                    ..
                } => {
                    later.extend(arguments.iter().rev());
                    receiver
                }
                ExprKind::Field { value, .. } => value,
                ExprKind::Int(_)
                | ExprKind::Decimal(_)
                | ExprKind::Bool(_)
                | ExprKind::Text(_)
                | ExprKind::Path(_)
                | ExprKind::Record(_)
                | ExprKind::List(_)
                | ExprKind::Tuple(_)
                | ExprKind::Unary { .. }
                | ExprKind::Closure { .. }
                | ExprKind::If(_)
                | ExprKind::Match(_)
                | ExprKind::Block(_) => break,
            };
        }
        self.leaf(current);
        for value in later.into_iter().rev() {
            self.expression(value);
        }
    }

    fn leaf(&mut self, value: &Expr) {
        match &value.kind {
            ExprKind::Text(parts) => {
                for part in parts {
                    if let TextPart::Expression(value) = part {
                        self.expression(value);
                    }
                }
            }
            ExprKind::Path(path) => self.value_path(path),
            ExprKind::Record(record) => self.record(record),
            ExprKind::List(values) | ExprKind::Tuple(values) => {
                for value in values {
                    self.expression(value);
                }
            }
            ExprKind::Unary { operand, .. } => self.expression(operand),
            ExprKind::Closure { parameters, body } => {
                let mark = self.locals.len();
                for parameter in parameters {
                    self.declare(local(
                        parameter,
                        Meaning::Parameter {
                            at: parameter.span.start,
                        },
                    ));
                }
                self.expression(body);
                self.locals.truncate(mark);
            }
            ExprKind::If(choice) => {
                self.expression(&choice.condition);
                self.block(&choice.then);
                self.expression(&choice.otherwise);
            }
            ExprKind::Match(choice) => {
                self.expression(&choice.value);
                for case in &choice.cases {
                    let mark = self.locals.len();
                    self.pattern(&case.pattern);
                    self.expression(&case.value);
                    self.locals.truncate(mark);
                }
            }
            ExprKind::Block(block) => self.block(block),
            ExprKind::Int(_)
            | ExprKind::Decimal(_)
            | ExprKind::Bool(_)
            | ExprKind::Binary { .. }
            | ExprKind::Call { .. }
            | ExprKind::Method { .. }
            | ExprKind::Field { .. } => {}
        }
    }

    fn record(&mut self, record: &Record) {
        self.type_path(&record.ty);
        for field in &record.fields {
            self.expression(&field.value);
        }
        if let Some(base) = &record.base {
            self.expression(base);
        }
        let names: Vec<&Name> = record.fields.iter().map(|field| &field.name).collect();
        self.distinct(&names);
    }

    fn pattern(&mut self, pattern: &Pattern) {
        match &pattern.kind {
            PatternKind::Any
            | PatternKind::Int(_)
            | PatternKind::Text(_)
            | PatternKind::Bool(_) => {}
            PatternKind::Name(name) => self.declare(Local {
                name: Name {
                    text: name.clone(),
                    span: pattern.span,
                },
                meaning: Meaning::NameOfAPattern {
                    at: pattern.span.start,
                },
            }),
            PatternKind::Variant { path, patterns } => {
                self.pattern_path(path);
                for pattern in patterns {
                    self.pattern(pattern);
                }
            }
            PatternKind::Tuple(patterns) => {
                for pattern in patterns {
                    self.pattern(pattern);
                }
            }
            PatternKind::List { patterns, rest } => {
                for pattern in patterns {
                    self.pattern(pattern);
                }
                if let Some(rest) = rest {
                    self.declare(local(
                        rest,
                        Meaning::NameOfAPattern {
                            at: rest.span.start,
                        },
                    ));
                }
            }
        }
    }
}
