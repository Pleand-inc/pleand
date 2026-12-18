use pleand_syntax::{Expr, ExprKind};

use crate::checker::{Checker, Typed};
use crate::fault::Problem;
use crate::requirements::Requirement;
use crate::types::{Shape, Ty, BOOL, INT, UNKNOWN};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListFunction {
    Map,
    Filter,
    FlatMap,
    Fold,
    Zip,
    Contains,
    Len,
}

impl ListFunction {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "map" => Self::Map,
            "filter" => Self::Filter,
            "flat_map" => Self::FlatMap,
            "fold" => Self::Fold,
            "zip" => Self::Zip,
            "contains" => Self::Contains,
            "len" => Self::Len,
            _ => return None,
        })
    }
}

impl Checker {
    pub(crate) fn closure(&mut self, value: &Expr, taken: Option<Ty>) -> Ty {
        let ExprKind::Closure { parameters, body } = &value.kind else {
            return UNKNOWN;
        };
        let (types, result) = match taken.map(|taken| self.types.shape_of_the_head(taken)) {
            Some(Shape::Function {
                parameters: types,
                result,
            }) => {
                if types.len() != parameters.len() {
                    let problem = Problem::CountOfParameters {
                        takes: types.len(),
                        given: parameters.len(),
                    };
                    self.fault(problem, value.span);
                    for parameter in parameters {
                        self.locals.insert(parameter.span.start, UNKNOWN);
                    }
                    self.expression(body, Some(UNKNOWN));
                    return UNKNOWN;
                }
                (types, Some(result))
            }
            Some(Shape::Unknown) => (vec![UNKNOWN; parameters.len()], Some(UNKNOWN)),
            _ => {
                let types = parameters.iter().map(|_| self.types.open()).collect();
                (types, None)
            }
        };
        for (parameter, ty) in parameters.iter().zip(&types) {
            self.locals.insert(parameter.span.start, *ty);
            let left = Typed {
                span: parameter.span,
                ty: *ty,
            };
            self.may_stay_open(left, &parameter.text);
        }
        let found = self.expression(body, result);
        self.types.function(&types, found)
    }

    fn arguments(&mut self, arguments: &[Expr], taken: &[Ty]) {
        for (place, argument) in arguments.iter().enumerate() {
            let taken = taken.get(place).copied().unwrap_or(UNKNOWN);
            self.expression(argument, Some(taken));
        }
    }

    fn take_the_part_of_an_option(&mut self, result: Typed, taken: Option<Ty>) {
        let Some(taken) = taken else {
            return;
        };
        if let (Shape::Option(part), Shape::Option(taken)) = (
            self.types.shape_of_the_head(result.ty),
            self.types.shape_of_the_head(taken),
        ) {
            if let Shape::Open(_) = self.types.shape_of_the_head(part) {
                self.fit(
                    taken,
                    Typed {
                        span: result.span,
                        ty: part,
                    },
                );
            }
        }
    }

    pub(crate) fn call(&mut self, value: &Expr, taken: Option<Ty>) -> Ty {
        let ExprKind::Call { callee, arguments } = &value.kind else {
            return UNKNOWN;
        };
        let ty = self.expression(callee, None);
        let (parameters, result) = match self.types.shape_of_the_head(ty) {
            Shape::Function { parameters, result } => (parameters, result),
            Shape::Open(_) => {
                let parameters: Vec<Ty> = arguments.iter().map(|_| self.types.open()).collect();
                let result = self.types.open();
                let function = self.types.function(&parameters, result);
                let callee = Typed {
                    span: callee.span,
                    ty: function,
                };
                self.fit(ty, callee);
                (parameters, result)
            }
            Shape::Unknown => {
                self.arguments(arguments, &[]);
                return UNKNOWN;
            }
            Shape::Text
            | Shape::Int
            | Shape::Decimal
            | Shape::Bool
            | Shape::Secret
            | Shape::Records
            | Shape::OnDrift
            | Shape::List(_)
            | Shape::Option(_)
            | Shape::Later(_)
            | Shape::Tuple(_)
            | Shape::Declared(_) => {
                let problem = Problem::NotAFunction(self.written_alone(ty));
                self.types.close(ty);
                self.fault(problem, callee.span);
                self.arguments(arguments, &[]);
                return UNKNOWN;
            }
        };
        if parameters.len() != arguments.len() {
            let problem = Problem::CountOfArguments {
                takes: parameters.len(),
                given: arguments.len(),
            };
            self.fault(problem, value.span);
            self.types.close(ty);
            self.arguments(arguments, &[]);
            return result;
        }
        let given = Typed {
            span: value.span,
            ty: result,
        };
        self.take_the_part_of_an_option(given, taken);
        self.arguments(arguments, &parameters);
        result
    }

    pub(crate) fn function_over_a_list(&mut self, value: &Expr) -> Ty {
        let ExprKind::Method {
            receiver,
            name,
            arguments,
        } = &value.kind
        else {
            return UNKNOWN;
        };
        let ty = self.expression(receiver, None);
        let part = match self.types.shape_of_the_head(ty) {
            Shape::List(part) => part,
            Shape::Open(_) => {
                let part = self.types.open();
                let list = Typed {
                    span: receiver.span,
                    ty: self.types.list(part),
                };
                self.fit(ty, list);
                part
            }
            Shape::Unknown => {
                self.arguments(arguments, &[]);
                return UNKNOWN;
            }
            Shape::Text
            | Shape::Int
            | Shape::Decimal
            | Shape::Bool
            | Shape::Secret
            | Shape::Records
            | Shape::OnDrift
            | Shape::Option(_)
            | Shape::Later(_)
            | Shape::Tuple(_)
            | Shape::Function { .. }
            | Shape::Declared(_) => {
                let problem = Problem::NotAList(self.written_alone(ty));
                self.types.close(ty);
                self.fault(problem, receiver.span);
                self.arguments(arguments, &[]);
                return UNKNOWN;
            }
        };
        let Some(function) = ListFunction::named(&name.text) else {
            self.fault(Problem::NoFunctionOverAList(name.text.clone()), name.span);
            self.arguments(arguments, &[]);
            return UNKNOWN;
        };
        let (parameters, result) = self.parameters_and_result(function, part);
        if parameters.len() != arguments.len() {
            let problem = Problem::CountOfArguments {
                takes: parameters.len(),
                given: arguments.len(),
            };
            self.fault(problem, value.span);
            self.arguments(arguments, &[]);
            return UNKNOWN;
        }
        self.arguments(arguments, &parameters);
        if function == ListFunction::Contains {
            let compared = Typed {
                span: receiver.span,
                ty: part,
            };
            self.require(compared, Requirement::Comparison);
        }
        result
    }

    fn parameters_and_result(&mut self, function: ListFunction, part: Ty) -> (Vec<Ty>, Ty) {
        match function {
            ListFunction::Map => {
                let other = self.types.open();
                let change = self.types.function(&[part], other);
                (vec![change], self.types.list(other))
            }
            ListFunction::Filter => {
                let kept = self.types.function(&[part], BOOL);
                (vec![kept], self.types.list(part))
            }
            ListFunction::FlatMap => {
                let other = self.types.open();
                let others = self.types.list(other);
                let change = self.types.function(&[part], others);
                (vec![change], others)
            }
            ListFunction::Fold => {
                let sum = self.types.open();
                let step = self.types.function(&[sum, part], sum);
                (vec![sum, step], sum)
            }
            ListFunction::Zip => {
                let other = self.types.open();
                let pair = self.types.of(Shape::Tuple(vec![part, other]));
                let others = self.types.list(other);
                (vec![others], self.types.list(pair))
            }
            ListFunction::Contains => (vec![part], BOOL),
            ListFunction::Len => (Vec::new(), INT),
        }
    }
}
