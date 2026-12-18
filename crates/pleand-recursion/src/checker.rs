use std::collections::HashMap;

use pleand_names::{Meaning, Names};
use pleand_syntax::Span;

use crate::fault::{Fault, Problem};
use crate::functions::Call;
use crate::parts::Stands;

pub(crate) struct Checker {
    pub(crate) file: String,
    pub(crate) function: String,
    pub(crate) stands: HashMap<usize, Stands>,
    pub(crate) calls: Vec<Call>,
    names: Names,
    faults: Vec<Fault>,
}

impl Checker {
    pub(crate) fn new(names: Names) -> Self {
        Self {
            file: String::new(),
            function: String::new(),
            stands: HashMap::new(),
            calls: Vec::new(),
            names,
            faults: Vec::new(),
        }
    }

    pub(crate) fn meaning(&self, at: usize) -> Option<&Meaning> {
        self.names.meaning(&self.file, at)
    }

    pub(crate) fn fault(&mut self, problem: Problem, span: Span) {
        self.faults.push(Fault {
            file: self.file.clone(),
            problem,
            span,
        });
    }

    pub(crate) fn finish(mut self) -> Vec<Fault> {
        self.faults.sort_by(|one, other| {
            (&one.file, one.span.start).cmp(&(&other.file, other.span.start))
        });
        self.faults
    }
}
