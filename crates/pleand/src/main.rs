mod check;
mod command_line;
mod fault;
mod placement;
mod project;

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use crate::check::{outcome_of, Outcome};
use crate::command_line::folder_to_check;

const STATUS_OF_A_FAULT: u8 = 1;

const STATUS_OF_A_COMMAND_LINE_THAT_CHECKS_NOTHING: u8 = 2;

fn result_line(files: usize) -> String {
    let noun = if files == 1 { "file" } else { "files" };
    format!("checked the text of {files} {noun}; their types and their references were not checked")
}

fn status_of(outcome: &Outcome) -> ExitCode {
    if outcome.faults.is_empty() {
        println!("{}", result_line(outcome.files));
        return ExitCode::SUCCESS;
    }
    for fault in &outcome.faults {
        eprint!("{fault}");
    }
    ExitCode::from(STATUS_OF_A_FAULT)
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
    match outcome_of(&folder) {
        Ok(outcome) => status_of(&outcome),
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::from(STATUS_OF_A_COMMAND_LINE_THAT_CHECKS_NOTHING)
        }
    }
}
