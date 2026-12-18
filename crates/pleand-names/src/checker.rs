use std::collections::{BTreeMap, HashMap};
use std::mem;

use pleand_syntax::{File, Name, Span};

use crate::built_in::BuiltIn;
use crate::fault::{Fault, Problem};
use crate::meaning::{Meaning, Names};
use crate::project::Project;

pub(crate) enum TopKind {
    Own,
    Brought(Option<Meaning>),
}

pub(crate) struct Top {
    pub(crate) span: Span,
    pub(crate) kind: TopKind,
}

pub(crate) struct Local {
    pub(crate) name: Name,
    pub(crate) meaning: Meaning,
}

pub(crate) enum Reach {
    Found(Meaning),
    Silent,
    Missing,
}

struct Repeat {
    name: String,
    span: Span,
    earlier: usize,
}

pub(crate) struct UseOfAName {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) span: Span,
}

pub(crate) struct UseOfAFile {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) span: Span,
}

pub(crate) struct Checker {
    pub(crate) project: Project,
    pub(crate) file: usize,
    pub(crate) path: String,
    pub(crate) module: Option<String>,
    pub(crate) top: HashMap<String, Top>,
    pub(crate) locals: Vec<Local>,
    pub(crate) current: Option<String>,
    pub(crate) uses_of_names: Vec<UseOfAName>,
    pub(crate) uses_of_files: Vec<UseOfAFile>,
    meanings: BTreeMap<usize, Meaning>,
    repeats: Vec<Repeat>,
    faults: Vec<Fault>,
    names: Names,
}

fn place_of(fault: &Fault) -> Option<(usize, usize)> {
    fault.span.map(|span| (span.start, span.end))
}

impl Checker {
    pub(crate) fn new(project: Project, faults: Vec<Fault>) -> Self {
        Self {
            project,
            file: 0,
            path: String::new(),
            module: None,
            top: HashMap::new(),
            locals: Vec::new(),
            current: None,
            uses_of_names: Vec::new(),
            uses_of_files: Vec::new(),
            meanings: BTreeMap::new(),
            repeats: Vec::new(),
            faults,
            names: Names::default(),
        }
    }

    pub(crate) fn file(&mut self, index: usize, tree: &File) {
        let Some(facts) = self.project.files.get(index) else {
            return;
        };
        self.file = index;
        self.path = facts.path.clone();
        self.module = facts.module.clone();
        self.top.clear();
        self.uses_of_names.clear();
        self.top_names(tree);
        self.items(tree);
        self.circles_of_names(tree);
        for repeat in mem::take(&mut self.repeats) {
            let line = tree.line_of(repeat.earlier);
            self.fault(
                Problem::GivenAgain {
                    name: repeat.name,
                    line,
                },
                repeat.span,
            );
        }
        let meanings = mem::take(&mut self.meanings);
        self.names.files.insert(self.path.clone(), meanings);
    }

    pub(crate) fn finish(mut self) -> Result<Names, Vec<Fault>> {
        self.circles_of_files();
        if self.faults.is_empty() {
            return Ok(self.names);
        }
        let mut faults = self.faults;
        faults.sort_by(|one, other| {
            one.file
                .cmp(&other.file)
                .then_with(|| place_of(one).cmp(&place_of(other)))
        });
        Err(faults)
    }

    pub(crate) fn fault(&mut self, problem: Problem, span: Span) {
        self.faults.push(Fault {
            file: self.path.clone(),
            problem,
            span: Some(span),
        });
    }

    pub(crate) fn fault_of_a_file(&mut self, fault: Fault) {
        self.faults.push(fault);
    }

    pub(crate) fn repeat(&mut self, name: &Name, earlier: usize) {
        self.repeats.push(Repeat {
            name: name.text.clone(),
            span: name.span,
            earlier,
        });
    }

    pub(crate) fn mean(&mut self, span: Span, meaning: Meaning) {
        if let (Meaning::Item { file, name }, Some(from)) = (&meaning, &self.current) {
            if *file == self.path {
                self.uses_of_names.push(UseOfAName {
                    from: from.clone(),
                    to: name.clone(),
                    span,
                });
            }
        }
        self.meanings.insert(span.start, meaning);
    }

    pub(crate) fn declare(&mut self, local: Local) {
        let name = &local.name;
        let earlier = self
            .locals
            .iter()
            .find(|other| other.name.text == name.text)
            .map(|other| other.name.span)
            .or_else(|| self.top.get(&name.text).map(|top| top.span));
        if let Some(earlier) = earlier {
            self.repeat(name, earlier.start);
        } else if BuiltIn::named(&name.text).is_some() {
            self.fault(Problem::BuiltInGivenAgain(name.text.clone()), name.span);
        }
        self.locals.push(local);
    }

    pub(crate) fn reach(&self, name: &str) -> Reach {
        if let Some(local) = self.locals.iter().find(|local| local.name.text == name) {
            return Reach::Found(local.meaning.clone());
        }
        if let Some(top) = self.top.get(name) {
            return match &top.kind {
                TopKind::Own => Reach::Found(Meaning::Item {
                    file: self.path.clone(),
                    name: name.to_owned(),
                }),
                TopKind::Brought(Some(meaning)) => Reach::Found(meaning.clone()),
                TopKind::Brought(None) => Reach::Silent,
            };
        }
        BuiltIn::named(name).map_or(Reach::Missing, |built_in| {
            Reach::Found(Meaning::BuiltIn(built_in))
        })
    }

    pub(crate) fn value_name(&mut self, name: &Name) {
        match self.reach(&name.text) {
            Reach::Found(meaning) => self.mean(name.span, meaning),
            Reach::Silent => {}
            Reach::Missing => self.fault(Problem::NotInReach(name.text.clone()), name.span),
        }
    }
}
