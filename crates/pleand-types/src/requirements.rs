use std::collections::HashSet;

use crate::checker::{Checker, Typed};
use crate::declared::Body;
use crate::fault::Problem;
use crate::provider::{Kind, Presence};
use crate::types::{Shape, Ty, TEXT, UNKNOWN};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Requirement {
    Number(&'static str),
    Order(&'static str),
    Comparison,
    InAText,
    Thing,
    ListOfThings,
    Target,
}

impl Checker {
    fn is_decided(&self, ty: Ty, requirement: Requirement) -> bool {
        match requirement {
            Requirement::Comparison | Requirement::ListOfThings => !self.types.is_open(ty),
            Requirement::Number(_)
            | Requirement::Order(_)
            | Requirement::InAText
            | Requirement::Thing
            | Requirement::Target => !matches!(self.types.shape(ty), Shape::Open(_)),
        }
    }

    pub(crate) fn require(&mut self, value: Typed, requirement: Requirement) -> bool {
        let ty = self.types.resolved(value.ty);
        if ty == UNKNOWN {
            return true;
        }
        if !self.is_decided(ty, requirement) {
            self.requirements.push((value, requirement));
            return true;
        }
        match self.broken_by(ty, requirement) {
            None => true,
            Some(problem) => {
                self.types.close(ty);
                self.fault(problem, value.span);
                false
            }
        }
    }

    fn broken_by(&mut self, ty: Ty, requirement: Requirement) -> Option<Problem> {
        let shape = self.types.shape(ty).clone();
        let problem: fn(String) -> Problem = match requirement {
            Requirement::Number(operator) => {
                if matches!(shape, Shape::Int | Shape::Decimal) {
                    return None;
                }
                return Some(self.operator_does_not_take(operator, ty));
            }
            Requirement::Order(operator) => {
                if matches!(shape, Shape::Int | Shape::Decimal | Shape::Text) {
                    return None;
                }
                return Some(self.operator_does_not_take(operator, ty));
            }
            Requirement::Comparison => {
                let holds = self.held_and_not_compared(ty)?;
                return Some(Problem::NotCompared {
                    given: self.written_alone(ty),
                    holds: holds.to_owned(),
                });
            }
            Requirement::InAText => {
                if self.has_one_written_form(&shape) {
                    return None;
                }
                Problem::NotInAText
            }
            Requirement::Thing => {
                if self.is_of_a_provider(ty, Kind::Thing) {
                    return None;
                }
                Problem::NotAThing
            }
            Requirement::ListOfThings => {
                if self.is_a_list_of_things(&shape) {
                    return None;
                }
                Problem::NotAListOfThings
            }
            Requirement::Target => {
                if self.is_of_a_provider(ty, Kind::Target) {
                    return None;
                }
                Problem::NotATarget
            }
        };
        Some(problem(self.written_alone(ty)))
    }

    pub(crate) fn operator_does_not_take(&mut self, operator: &str, ty: Ty) -> Problem {
        Problem::OperatorDoesNotTake {
            operator: operator.to_owned(),
            given: self.written_alone(ty),
        }
    }

    fn body_of(&self, shape: &Shape) -> Option<&Body> {
        let Shape::Declared(place) = shape else {
            return None;
        };
        self.declared.get(*place).map(|declared| &declared.body)
    }

    fn has_one_written_form(&self, shape: &Shape) -> bool {
        match self.body_of(shape) {
            Some(Body::Enum(variants)) => variants.iter().all(|(_, types)| types.is_empty()),
            Some(Body::Struct(_) | Body::Provided { .. }) => false,
            None => matches!(
                shape,
                Shape::Text | Shape::Int | Shape::Decimal | Shape::OnDrift
            ),
        }
    }

    fn is_of_a_provider(&self, ty: Ty, wanted: Kind) -> bool {
        matches!(
            self.body_of(self.types.shape(ty)),
            Some(Body::Provided { kind, .. }) if *kind == wanted
        )
    }

    fn is_a_list_of_things(&self, shape: &Shape) -> bool {
        let Shape::List(pair) = shape else {
            return false;
        };
        match self.types.shape(*pair) {
            Shape::Unknown | Shape::Open(_) => true,
            Shape::Tuple(parts) => match parts.as_slice() {
                [name, thing] => {
                    (*name == TEXT || *name == UNKNOWN)
                        && (*thing == UNKNOWN || self.is_of_a_provider(*thing, Kind::Thing))
                }
                _ => false,
            },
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
            | Shape::Function { .. }
            | Shape::Declared(_) => false,
        }
    }

    fn parts_that_are_compared(&self, shape: &Shape) -> Vec<Ty> {
        match self.body_of(shape) {
            None => shape.parts(),
            Some(Body::Struct(fields)) => fields.iter().map(|(_, ty)| *ty).collect(),
            Some(Body::Enum(variants)) => variants
                .iter()
                .flat_map(|(_, types)| types.iter().copied())
                .collect(),
            Some(Body::Provided { fields, .. }) => fields
                .iter()
                .filter(|field| field.presence != Presence::Assigned)
                .map(|field| field.ty)
                .collect(),
        }
    }

    fn held_and_not_compared(&mut self, ty: Ty) -> Option<&'static str> {
        let mut seen = HashSet::new();
        let mut waiting = vec![ty];
        while let Some(ty) = waiting.pop() {
            if self.comparable.contains(&ty) || !seen.insert(ty) {
                continue;
            }
            match self.types.shape(ty) {
                Shape::Function { .. } => return Some("a function"),
                Shape::Secret => return Some("a `Secret`"),
                Shape::Records => return Some("a `Records`"),
                Shape::Later(_) => return Some("a `Later`"),
                shape @ (Shape::Unknown
                | Shape::Open(_)
                | Shape::Text
                | Shape::Int
                | Shape::Decimal
                | Shape::Bool
                | Shape::OnDrift
                | Shape::List(_)
                | Shape::Option(_)
                | Shape::Tuple(_)
                | Shape::Declared(_)) => waiting.extend(self.parts_that_are_compared(shape)),
            }
        }
        self.comparable.extend(seen);
        None
    }
}
