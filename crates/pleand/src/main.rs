mod check;
mod command_line;
mod comparison;
mod generate;
mod migrations;
mod not_done;
mod plan;
mod project;
mod stack;
mod stop;

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use crate::check::checked;
use crate::command_line::{command_of, Command};
use crate::generate::generated;
use crate::plan::planned;
use crate::stack::on_the_stack_of_a_check;
use crate::stop::Stop;

const STATUS_OF_A_FAULT: u8 = 1;

const STATUS_OF_A_COMMAND_LINE_THAT_DOES_NOTHING: u8 = 2;

fn status_of(stop: &Stop) -> u8 {
    match stop {
        Stop::NoProject(_) => STATUS_OF_A_COMMAND_LINE_THAT_DOES_NOTHING,
        Stop::NotStarted(_) | Stop::Faults(_) | Stop::AnswersMissing(_) => STATUS_OF_A_FAULT,
    }
}

fn result_of(command: &Command) -> Result<String, Stop> {
    match command {
        Command::Check(folder) => checked(folder),
        Command::Generate(generate) => generated(generate),
        Command::Plan(plan) => planned(plan),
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
    let result = on_the_stack_of_a_check(|| result_of(&command));
    match result.map_err(Stop::NotStarted).flatten() {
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
