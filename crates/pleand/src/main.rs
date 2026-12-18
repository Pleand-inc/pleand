mod check;
mod command_line;
mod fault;
mod placement;
mod project;
mod providers;

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use crate::check::{outcome_of, Failure, Outcome};
use crate::command_line::folder_to_check;
use crate::providers::providers;

const STATUS_OF_A_FAULT: u8 = 1;

const STATUS_OF_A_COMMAND_LINE_THAT_CHECKS_NOTHING: u8 = 2;

fn result_line(files: usize, things: usize) -> String {
    let of_files = if files == 1 {
        "file, which manages"
    } else {
        "files, which manage"
    };
    let of_things = if things == 1 { "thing" } else { "things" };
    format!(
        "checked the text, the names, the types, the recursion, the values, the references and the environments of {files} {of_files} {things} {of_things}; their migrations were not checked"
    )
}

fn status_of(outcome: &Outcome) -> ExitCode {
    match outcome {
        Outcome::Checked { files, things } => {
            println!("{}", result_line(*files, *things));
            ExitCode::SUCCESS
        }
        Outcome::Faulty(faults) => {
            for fault in faults {
                eprint!("{fault}");
            }
            ExitCode::from(STATUS_OF_A_FAULT)
        }
    }
}

fn status_of_a_failure(failure: &Failure) -> u8 {
    match failure {
        Failure::Project(_) => STATUS_OF_A_COMMAND_LINE_THAT_CHECKS_NOTHING,
        Failure::MeaningNotChecked(_) => STATUS_OF_A_FAULT,
    }
}

fn main() -> ExitCode {
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let folder = match folder_to_check(&arguments) {
        Ok(folder) => folder,
        Err(failure) => {
            eprint!("{failure}");
            return ExitCode::from(STATUS_OF_A_COMMAND_LINE_THAT_CHECKS_NOTHING);
        }
    };
    match outcome_of(&folder, &providers()) {
        Ok(outcome) => status_of(&outcome),
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::from(status_of_a_failure(&failure))
        }
    }
}
