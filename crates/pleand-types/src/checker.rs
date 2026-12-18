use std::collections::{HashMap, HashSet};
use std::mem;

use pleand_names::{Meaning, Names};
use pleand_syntax::Span;

use crate::declared::Declared;
use crate::fault::{Fault, Problem};
use crate::requirements::Requirement;
use crate::solve::Clash;
use crate::types::{Shape, Ty, Types, UNKNOWN};

const LEVELS_OF_A_TYPE: usize = 256;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Typed {
    pub(crate) span: Span,
    pub(crate) ty: Ty,
}

pub(crate) struct Left {
    pub(crate) value: Typed,
    pub(crate) named: String,
}

pub(crate) struct Checker {
    pub(crate) types: Types,
    pub(crate) declared: Vec<Declared>,
    pub(crate) names: Names,
    pub(crate) file: String,
    pub(crate) locals: HashMap<usize, Ty>,
    pub(crate) comparable: HashSet<Ty>,
    pub(crate) requirements: Vec<(Typed, Requirement)>,
    places_of_the_declared: HashMap<String, HashMap<String, usize>>,
    values: HashMap<String, HashMap<String, Ty>>,
    left_open: Vec<Left>,
    open_values: Vec<Typed>,
    faults: Vec<Fault>,
}

impl Checker {
    pub(crate) fn new(names: Names) -> Self {
        Self {
            types: Types::new(),
            declared: Vec::new(),
            names,
            file: String::new(),
            locals: HashMap::new(),
            comparable: HashSet::new(),
            requirements: Vec::new(),
            places_of_the_declared: HashMap::new(),
            values: HashMap::new(),
            left_open: Vec::new(),
            open_values: Vec::new(),
            faults: Vec::new(),
        }
    }

    pub(crate) fn finish(mut self) -> Vec<Fault> {
        self.faults.sort_by(|one, other| {
            one.file.cmp(&other.file).then_with(|| {
                (one.span.start, one.span.end).cmp(&(other.span.start, other.span.end))
            })
        });
        self.faults
    }

    pub(crate) fn declare(&mut self, module: &str, declared: Declared) {
        self.places_of_the_declared
            .entry(module.to_owned())
            .or_default()
            .insert(declared.name.clone(), self.declared.len());
        self.declared.push(declared);
    }

    pub(crate) fn declared_type(&self, module: &str, name: &str) -> Option<usize> {
        self.places_of_the_declared.get(module)?.get(name).copied()
    }

    pub(crate) fn give(&mut self, name: &str, ty: Ty) {
        self.values
            .entry(self.file.clone())
            .or_default()
            .insert(name.to_owned(), ty);
    }

    pub(crate) fn value(&self, file: &str, name: &str) -> Option<Ty> {
        self.values.get(file)?.get(name).copied()
    }

    pub(crate) fn meaning(&self, at: usize) -> Option<Meaning> {
        self.names.meaning(&self.file, at).cloned()
    }

    pub(crate) fn fault(&mut self, problem: Problem, span: Span) -> Ty {
        self.faults.push(Fault {
            file: self.file.clone(),
            problem,
            span,
        });
        UNKNOWN
    }

    pub(crate) fn may_stay_open(&mut self, value: Typed, named: &str) {
        self.left_open.push(Left {
            value,
            named: named.to_owned(),
        });
    }

    pub(crate) fn settled(&mut self, value: Typed) -> Ty {
        let ty = self.types.resolved(value.ty);
        if self.types.depth(ty) > LEVELS_OF_A_TYPE {
            self.types.close(ty);
            return self.fault(Problem::TooDeep, value.span);
        }
        if self.types.is_open(ty) {
            self.open_values.push(Typed {
                span: value.span,
                ty,
            });
        }
        ty
    }

    pub(crate) fn clash(&mut self, clash: &Clash, types: [Ty; 2]) -> Problem {
        let problem = match clash {
            Clash::HoldsItself => Problem::HoldsItself,
            Clash::Types => {
                let [taken, given] = self.written(types);
                Problem::Misfit { taken, given }
            }
        };
        for ty in types {
            self.types.close(ty);
        }
        problem
    }

    pub(crate) fn fit(&mut self, taken: Ty, value: Typed) -> Ty {
        match self.types.make_one(taken, value.ty) {
            Ok(()) => self.settled(value),
            Err(clash) => {
                let problem = self.clash(&clash, [taken, value.ty]);
                self.fault(problem, value.span)
            }
        }
    }

    pub(crate) fn end_of_an_item(&mut self) {
        let left_open = mem::take(&mut self.left_open);
        for left in &left_open {
            if let Shape::Open(_) = self.types.shape_of_the_head(left.value.ty) {
                self.left_open_at(left);
            }
        }
        for left in &left_open {
            let ty = self.types.resolved(left.value.ty);
            if self.types.is_open(ty) {
                self.left_open_at(left);
            }
        }
        for (value, requirement) in mem::take(&mut self.requirements) {
            self.require(value, requirement);
        }
        self.requirements.clear();
        self.end_of_the_open_values();
        self.locals.clear();
    }

    fn left_open_at(&mut self, left: &Left) {
        self.types.close(left.value.ty);
        self.fault(Problem::NotKnown(left.named.clone()), left.value.span);
    }

    fn end_of_the_open_values(&mut self) {
        for value in mem::take(&mut self.open_values) {
            let ty = self.types.resolved(value.ty);
            if self.types.depth(ty) > LEVELS_OF_A_TYPE {
                self.fault(Problem::TooDeep, value.span);
                return;
            }
        }
    }
}
