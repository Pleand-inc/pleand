use pleand_names::{BuiltIn, BuiltInFunction, BuiltInVariant, Meaning};
use pleand_syntax::{
    BinaryOperator, Block, Expr, ExprKind, If, Name, Path, Record, TextPart, UnaryOperator,
};

use crate::checker::{Checker, Typed};
use crate::declared::{joined, Body, FieldOfAThing};
use crate::fault::Problem;
use crate::provider::Presence;
use crate::requirements::Requirement;
use crate::types::{Shape, Ty, BOOL, DECIMAL, INT, ON_DRIFT, RECORDS, SECRET, TEXT, UNKNOWN};

fn written(operator: BinaryOperator) -> &'static str {
    match operator {
        BinaryOperator::Multiply => "*",
        BinaryOperator::Add => "+",
        BinaryOperator::Subtract => "-",
        BinaryOperator::Equal => "==",
        BinaryOperator::NotEqual => "!=",
        BinaryOperator::Less => "<",
        BinaryOperator::LessOrEqual => "<=",
        BinaryOperator::Greater => ">",
        BinaryOperator::GreaterOrEqual => ">=",
        BinaryOperator::And => "&&",
        BinaryOperator::Or => "||",
    }
}

impl Checker {
    pub(crate) fn expression(&mut self, value: &Expr, taken: Option<Ty>) -> Ty {
        let found = Typed {
            span: value.span,
            ty: self.found(value, taken),
        };
        match taken {
            Some(taken) => self.fit(taken, found),
            None => self.settled(found),
        }
    }

    fn found(&mut self, value: &Expr, taken: Option<Ty>) -> Ty {
        match &value.kind {
            ExprKind::Int(_) => INT,
            ExprKind::Decimal(_) => DECIMAL,
            ExprKind::Bool(_) => BOOL,
            ExprKind::Text(parts) => self.text(parts),
            ExprKind::Path(path) => self.value_of_a_path(path),
            ExprKind::Record(record) => self.record(record),
            ExprKind::List(_) => self.list(value, taken),
            ExprKind::Tuple(values) => self.tuple(values, taken),
            ExprKind::Call { .. } => self.call(value, taken),
            ExprKind::Field { value, name } => self.field(value, name),
            ExprKind::Method { .. } => self.function_over_a_list(value),
            ExprKind::Unary { operator, operand } => self.unary(*operator, operand),
            ExprKind::Binary { .. } => self.binary(value),
            ExprKind::Closure { .. } => self.closure(value, taken),
            ExprKind::If(choice) => self.choice(choice, taken),
            ExprKind::Match(choice) => self.match_of(choice, taken),
            ExprKind::Block(block) => self.block(block, taken),
        }
    }

    fn text(&mut self, parts: &[TextPart]) -> Ty {
        for part in parts {
            if let TextPart::Expression(value) = part {
                let ty = self.expression(value, None);
                let value = Typed {
                    span: value.span,
                    ty,
                };
                self.require(value, Requirement::InAText);
            }
        }
        TEXT
    }

    fn value_of_a_path(&mut self, path: &Path) -> Ty {
        match self.meaning(path.span.start) {
            Some(Meaning::BuiltIn(BuiltIn::Variant(BuiltInVariant::Some))) => {
                let part = self.part_that_may_stay_open(path);
                let result = self.types.option(part);
                self.types.function(&[part], result)
            }
            Some(Meaning::BuiltIn(BuiltIn::Variant(BuiltInVariant::None))) => {
                let part = self.part_that_may_stay_open(path);
                self.types.option(part)
            }
            Some(meaning) => self.value_of(&meaning),
            None => UNKNOWN,
        }
    }

    fn part_that_may_stay_open(&mut self, path: &Path) -> Ty {
        let part = self.types.open();
        let left = Typed {
            span: path.span,
            ty: part,
        };
        self.may_stay_open(left, &joined(path));
        part
    }

    pub(crate) fn value_of(&mut self, meaning: &Meaning) -> Ty {
        match meaning {
            Meaning::Parameter { at } | Meaning::Line { at } | Meaning::NameOfAPattern { at } => {
                self.locals.get(at).copied().unwrap_or(UNKNOWN)
            }
            Meaning::Item { file, name } => self.value(file, name).unwrap_or(UNKNOWN),
            Meaning::Variant { .. } => {
                let Some((ty, parts)) = self.variant(meaning) else {
                    return UNKNOWN;
                };
                if parts.is_empty() {
                    return ty;
                }
                self.types.function(&parts, ty)
            }
            Meaning::BuiltIn(BuiltIn::Variant(
                BuiltInVariant::Fail | BuiltInVariant::Revert | BuiltInVariant::Ignore,
            )) => ON_DRIFT,
            Meaning::BuiltIn(BuiltIn::Function(function)) => self.built_in_function(*function),
            Meaning::BuiltIn(
                BuiltIn::Type(_) | BuiltIn::Variant(BuiltInVariant::Some | BuiltInVariant::None),
            )
            | Meaning::TypeOfAProvider { .. } => UNKNOWN,
        }
    }

    fn built_in_function(&mut self, function: BuiltInFunction) -> Ty {
        let (parameters, result) = match function {
            BuiltInFunction::Div | BuiltInFunction::Rem => (vec![INT, INT], INT),
            BuiltInFunction::Round => (vec![DECIMAL, INT], DECIMAL),
            BuiltInFunction::Range => (vec![INT, INT], self.types.list(INT)),
            BuiltInFunction::Secret => (vec![TEXT], SECRET),
            BuiltInFunction::Postgres => (vec![SECRET], RECORDS),
        };
        self.types.function(&parameters, result)
    }

    fn list(&mut self, value: &Expr, taken: Option<Ty>) -> Ty {
        let ExprKind::List(values) = &value.kind else {
            return UNKNOWN;
        };
        let part = match taken.map(|taken| self.types.shape_of_the_head(taken)) {
            Some(Shape::List(part)) => part,
            Some(Shape::Unknown) => UNKNOWN,
            _ => self.types.open(),
        };
        if values.is_empty() {
            let left = Typed {
                span: value.span,
                ty: part,
            };
            self.may_stay_open(left, "[]");
        }
        let mut has_a_fault = false;
        for value in values {
            has_a_fault |= self.expression(value, Some(part)) == UNKNOWN;
        }
        self.types.list(if has_a_fault { UNKNOWN } else { part })
    }

    fn tuple(&mut self, values: &[Expr], taken: Option<Ty>) -> Ty {
        let taken = match taken.map(|taken| self.types.shape_of_the_head(taken)) {
            Some(Shape::Tuple(parts)) if parts.len() == values.len() => {
                parts.into_iter().map(Some).collect()
            }
            Some(Shape::Unknown) => vec![Some(UNKNOWN); values.len()],
            _ => vec![None; values.len()],
        };
        let parts = values
            .iter()
            .zip(taken)
            .map(|(value, taken)| self.expression(value, taken))
            .collect();
        self.types.of(Shape::Tuple(parts))
    }

    fn unary(&mut self, operator: UnaryOperator, operand: &Expr) -> Ty {
        match operator {
            UnaryOperator::Not => self.of_a_bool("!", operand),
            UnaryOperator::Negate => {
                let ty = self.expression(operand, None);
                let value = Typed {
                    span: operand.span,
                    ty,
                };
                if self.require(value, Requirement::Number("-")) {
                    ty
                } else {
                    UNKNOWN
                }
            }
        }
    }

    fn of_a_bool(&mut self, operator: &str, operand: &Expr) -> Ty {
        let ty = self.expression(operand, None);
        match self.types.make_one(BOOL, ty) {
            Ok(()) if ty == UNKNOWN => UNKNOWN,
            Ok(()) => BOOL,
            Err(_) => {
                let problem = self.operator_does_not_take(operator, ty);
                self.types.close(ty);
                self.fault(problem, operand.span)
            }
        }
    }

    fn binary(&mut self, value: &Expr) -> Ty {
        let ExprKind::Binary {
            operator,
            left,
            right,
        } = &value.kind
        else {
            return UNKNOWN;
        };
        let name = written(*operator);
        let requirement = match operator {
            BinaryOperator::And | BinaryOperator::Or => {
                let sides = [left, right].map(|side| self.of_a_bool(name, side));
                return if sides.contains(&UNKNOWN) {
                    UNKNOWN
                } else {
                    BOOL
                };
            }
            BinaryOperator::Multiply | BinaryOperator::Add | BinaryOperator::Subtract => {
                Requirement::Number(name)
            }
            BinaryOperator::Less
            | BinaryOperator::LessOrEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterOrEqual => Requirement::Order(name),
            BinaryOperator::Equal | BinaryOperator::NotEqual => Requirement::Comparison,
        };
        let ty = self.expression(left, None);
        let other = self.expression(right, Some(ty));
        let value = Typed {
            span: left.span,
            ty,
        };
        if ty == UNKNOWN || other == UNKNOWN || !self.require(value, requirement) {
            return UNKNOWN;
        }
        match requirement {
            Requirement::Number(_) => ty,
            Requirement::Order(_)
            | Requirement::Comparison
            | Requirement::InAText
            | Requirement::Thing
            | Requirement::ListOfThings
            | Requirement::Target => BOOL,
        }
    }

    fn choice(&mut self, choice: &If, taken: Option<Ty>) -> Ty {
        self.expression(&choice.condition, Some(BOOL));
        let side = taken.unwrap_or_else(|| self.types.open());
        let then = self.block(&choice.then, Some(side));
        let otherwise = self.expression(&choice.otherwise, Some(side));
        if then == UNKNOWN || otherwise == UNKNOWN {
            return UNKNOWN;
        }
        side
    }

    pub(crate) fn block(&mut self, block: &Block, taken: Option<Ty>) -> Ty {
        for line in &block.lines {
            let written = line.ty.as_ref().map(|ty| self.ty(ty));
            let found = self.expression(&line.value, written);
            self.locals
                .insert(line.name.span.start, written.unwrap_or(found));
        }
        self.expression(&block.value, taken)
    }

    fn record(&mut self, record: &Record) -> Ty {
        let found = match self.meaning(record.ty.span.start) {
            Some(Meaning::Item { file, name }) => self.declared_type(&file, &name),
            Some(Meaning::TypeOfAProvider { provider, name }) => {
                self.declared_type(&provider, &name)
            }
            Some(
                Meaning::BuiltIn(_)
                | Meaning::Variant { .. }
                | Meaning::Parameter { .. }
                | Meaning::Line { .. }
                | Meaning::NameOfAPattern { .. },
            )
            | None => None,
        };
        let body = found
            .and_then(|place| self.declared.get(place))
            .map(|declared| declared.body.clone());
        let fields = match body {
            Some(Body::Struct(fields)) => fields
                .into_iter()
                .map(|(name, ty)| FieldOfAThing {
                    presence: if matches!(self.types.shape(ty), Shape::Option(_)) {
                        Presence::Optional
                    } else {
                        Presence::Required
                    },
                    name,
                    ty,
                })
                .collect(),
            Some(Body::Provided { fields, .. }) => fields,
            Some(Body::Enum(_)) | None => {
                let ty = self.fault(Problem::NoFields(joined(&record.ty)), record.ty.span);
                for field in &record.fields {
                    self.expression(&field.value, Some(ty));
                }
                if let Some(base) = &record.base {
                    self.expression(base, Some(ty));
                }
                return ty;
            }
        };
        self.written_fields(record, &fields);
        let ty = found.map_or(UNKNOWN, |place| self.types.of(Shape::Declared(place)));
        match &record.base {
            Some(base) => {
                self.expression(base, Some(ty));
            }
            None => self.left_out(record, &fields),
        }
        ty
    }

    fn written_fields(&mut self, record: &Record, fields: &[FieldOfAThing]) {
        for field in &record.fields {
            let known = fields.iter().find(|known| known.name == field.name.text);
            let taken = match known {
                None => self.fault(
                    Problem::NoSuchField {
                        ty: joined(&record.ty),
                        field: field.name.text.clone(),
                    },
                    field.name.span,
                ),
                Some(known) if known.presence == Presence::Assigned => {
                    self.fault(Problem::Assigned(field.name.text.clone()), field.name.span)
                }
                Some(known) => known.ty,
            };
            self.expression(&field.value, Some(taken));
        }
    }

    fn left_out(&mut self, record: &Record, fields: &[FieldOfAThing]) {
        let missing: Vec<String> = fields
            .iter()
            .filter(|known| known.presence == Presence::Required)
            .filter(|known| {
                record
                    .fields
                    .iter()
                    .all(|field| field.name.text != known.name)
            })
            .map(|known| known.name.clone())
            .collect();
        if !missing.is_empty() {
            self.fault(
                Problem::LeftOut {
                    record: joined(&record.ty),
                    fields: missing,
                },
                record.ty.span,
            );
        }
    }

    fn field(&mut self, value: &Expr, name: &Name) -> Ty {
        let ty = self.expression(value, None);
        let shape = self.types.shape_of_the_head(ty);
        if shape == Shape::Unknown {
            return UNKNOWN;
        }
        if let Shape::Open(_) = shape {
            self.types.close(ty);
            let value_before = if let ExprKind::Path(path) = &value.kind {
                format!("`{}`", joined(path))
            } else {
                "the value".to_owned()
            };
            let problem = Problem::NotKnownBefore {
                value: value_before,
                field: name.text.clone(),
            };
            return self.fault(problem, value.span);
        }
        if let Some(found) = self.type_of_the_field(&shape, &name.text) {
            return found;
        }
        let problem = Problem::NoSuchField {
            ty: self.written_alone(ty),
            field: name.text.clone(),
        };
        self.types.close(ty);
        self.fault(problem, name.span)
    }

    fn type_of_the_field(&mut self, shape: &Shape, name: &str) -> Option<Ty> {
        let Shape::Declared(place) = shape else {
            return None;
        };
        match &self.declared.get(*place)?.body {
            Body::Enum(_) => None,
            Body::Struct(fields) => fields
                .iter()
                .find(|(field, _)| field == name)
                .map(|(_, ty)| *ty),
            Body::Provided { fields, .. } => {
                let field = fields.iter().find(|field| field.name == name)?;
                let (ty, presence) = (field.ty, field.presence);
                Some(match presence {
                    Presence::Required => ty,
                    Presence::Optional => self.types.option(ty),
                    Presence::Assigned => self.types.of(Shape::Later(ty)),
                })
            }
        }
    }
}
