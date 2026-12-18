mod check;
mod command_line;
mod comparison;
mod fault;
mod generate;
mod migrations;
mod placement;
mod plan;
mod project;
mod providers;
mod state;
mod stop;

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use crate::check::checked;
use crate::command_line::{command_of, Command};
use crate::generate::generated;
use crate::plan::planned;
use crate::providers::providers;
use crate::stop::Stop;

const STATUS_OF_A_FAULT: u8 = 1;

const STATUS_OF_A_COMMAND_LINE_THAT_DOES_NOTHING: u8 = 2;

fn status_of(stop: &Stop) -> u8 {
    match stop {
        Stop::NoProject(_) => STATUS_OF_A_COMMAND_LINE_THAT_DOES_NOTHING,
        Stop::NotStarted(_) | Stop::Faults(_) | Stop::AnswersMissing(_) => STATUS_OF_A_FAULT,
    }
}

fn main() -> ExitCode {
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let command = match command_of(&arguments) {
        Ok(command) => command,
        Err(failure) => {
            eprint!("{failure}");
            return ExitCode::from(STATUS_OF_A_COMMAND_LINE_THAT_DOES_NOTHING);
        }
    };
    let providers = providers();
    let result = match &command {
        Command::Check(folder) => checked(folder, &providers),
        Command::Generate(generate) => generated(generate, &providers),
        Command::Plan(plan) => planned(plan, &providers),
    };
    match result {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(stop) => {
            eprint!("{stop}");
            ExitCode::from(status_of(&stop))
        }
    }
}
