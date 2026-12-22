use std::fmt;

use pleand_syntax::{Placed, Span};

use crate::paths::PROJECT_FILE;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub file: String,
    pub message: String,
    pub span: Option<Span>,
}

pub(crate) enum Problem {
    PathOfNoFile,
    NoProjectFile,
    ChangesInNoMigration,
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PathOfNoFile => formatter.write_str(
                "no file of a folder has this path, because a part of it is empty, `.` or `..`",
            ),
            Self::NoProjectFile => write!(formatter, "the project holds no `{PROJECT_FILE}`"),
            Self::ChangesInNoMigration => formatter.write_str(
                "the project has changes that no migration holds, and `pleand generate` writes them",
            ),
        }
    }
}

impl Fault {
    pub fn of_a_file(file: &str, problem: &impl fmt::Display) -> Self {
        Self {
            file: file.to_owned(),
            message: problem.to_string(),
            span: None,
        }
    }

    pub(crate) fn of(file: &str, fault: &impl Placed) -> Self {
        Self {
            span: fault.span(),
            ..Self::of_a_file(file, fault)
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Placed for Fault {
    fn span(&self) -> Option<Span> {
        self.span
    }
}
