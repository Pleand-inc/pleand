use std::collections::BTreeMap;

use crate::built_in::BuiltIn;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Meaning {
    BuiltIn(BuiltIn),
    Item {
        file: String,
        name: String,
    },
    TypeOfAProvider {
        provider: String,
        name: String,
    },
    Variant {
        file: String,
        enumeration: String,
        name: String,
    },
    Parameter {
        at: usize,
    },
    Line {
        at: usize,
    },
    NameOfAPattern {
        at: usize,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    pub files: BTreeMap<String, BTreeMap<usize, Meaning>>,
}

impl Names {
    #[must_use]
    pub fn meaning(&self, file: &str, at: usize) -> Option<&Meaning> {
        self.files.get(file)?.get(&at)
    }
}
