use std::fmt;
use std::io;

use pleand_syntax::{printed, Placed};

use crate::project;

pub enum Stop {
    NoProject(project::Failure),
    NotStarted(io::Error),
    Faults(Vec<String>),
    AnswersMissing(String),
}

impl Stop {
    pub fn at(file: &str, fault: &impl Placed) -> Self {
        Self::Faults(vec![printed(fault, file, &[])])
    }
}

impl fmt::Display for Stop {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProject(failure) => writeln!(formatter, "{failure}"),
            Self::NotStarted(cause) => {
                writeln!(
                    formatter,
                    "error: the project could not be checked: {cause}"
                )
            }
            Self::Faults(faults) => formatter.write_str(&faults.concat()),
            Self::AnswersMissing(answers) => formatter.write_str(answers),
        }
    }
}
