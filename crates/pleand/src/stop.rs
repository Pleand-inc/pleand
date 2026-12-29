use std::fmt;
use std::io;

use pleand_project::{Fault, Texts};
use pleand_syntax::printed;

use crate::not_done::NotDone;
use crate::project;

pub enum Stop {
    NoProject(project::Failure),
    NotStarted(io::Error),
    Faults(Vec<String>),
    AnswersMissing(String),
}

impl Stop {
    pub fn at_each(faults: &[Fault], texts: &Texts) -> Self {
        let printed = faults.iter().map(|fault| {
            let bytes = texts.get(&fault.file).map_or(&[][..], Vec::as_slice);
            printed(fault, &fault.file, bytes)
        });
        Self::Faults(printed.collect())
    }

    pub fn at(file: &str, not_done: &NotDone) -> Self {
        Self::at_each(&[Fault::of_a_file(file, not_done)], &Texts::new())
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
