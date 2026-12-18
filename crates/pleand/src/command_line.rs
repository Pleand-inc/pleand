use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::PathBuf;

use pleand_migrations::{Answers, Rename};
use pleand_state::Address;
use pleand_syntax::is_the_name_of_a_value;

use crate::generate::Generate;
use crate::plan::{PlanOf, Start};

const USAGE: &str = "usage: pleand <command>

commands:
  check [<folder>]               checks the project in <folder>, or in the folder where it runs
  generate [<folder>] <options>  writes the next migration of that project
  plan [<folder>] <options>      prints what an environment would get, and carries out nothing

options of generate:
  --name <name>         the name of the migration
  --delete              agrees to each deletion
  --rename <old>=<new>  says that the thing at the address <old> has the address <new> now
  --no-rename           says that no other thing has a new address

options of plan, of which it takes one:
  --env <name>          the environment, whose records say what it has
  --after <migration>   the last migration that an environment has, or `nothing`
";

const CHECK: &str = "check";
const GENERATE: &str = "generate";
const PLAN: &str = "plan";
const AFTER: &str = "--after";
const ENVIRONMENT: &str = "--env";
const NO_MIGRATION: &str = "nothing";
const NAME: &str = "--name";
const DELETE: &str = "--delete";
const RENAME: &str = "--rename";
const NO_RENAME: &str = "--no-rename";

const FOLDER_WHERE_IT_RUNS: &str = ".";

pub enum Command {
    Check(PathBuf),
    Generate(Generate),
    Plan(PlanOf),
}

pub enum Failure {
    NoCommand,
    UnknownCommand(OsString),
    ArgumentsOfCheck,
    UnknownOption(&'static str, OsString),
    NoStart,
    TwoStarts,
    NoValue(&'static str),
    Twice(&'static str),
    SecondFolder(&'static str, OsString),
    NoName(OsString),
    NoAddresses(OsString),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCommand | Self::ArgumentsOfCheck => {}
            Self::UnknownCommand(command) => writeln!(
                formatter,
                "error: `{}` is no command of this version",
                command.to_string_lossy()
            )?,
            Self::UnknownOption(command, option) => writeln!(
                formatter,
                "error: `{command}` has no option `{}`",
                option.to_string_lossy()
            )?,
            Self::NoStart => writeln!(
                formatter,
                "error: `{PLAN}` needs `{ENVIRONMENT} <name>` or `{AFTER} <migration>`"
            )?,
            Self::TwoStarts => writeln!(
                formatter,
                "error: `{PLAN}` takes one of `{ENVIRONMENT}` and `{AFTER}`"
            )?,
            Self::NoValue(option) => writeln!(formatter, "error: `{option}` needs a value")?,
            Self::Twice(option) => writeln!(formatter, "error: `{option}` is given twice")?,
            Self::SecondFolder(command, folder) => writeln!(
                formatter,
                "error: `{command}` takes one folder, and `{}` is the second",
                folder.to_string_lossy()
            )?,
            Self::NoName(name) => writeln!(
                formatter,
                "error: `{}` is no name of a migration: it starts with a lower-case letter or `_`, holds letters of ASCII, digits and `_` only, and is no keyword",
                name.to_string_lossy()
            )?,
            Self::NoAddresses(value) => writeln!(
                formatter,
                "error: `{}` is not two addresses, such as `shop.old=shop.new`",
                value.to_string_lossy()
            )?,
        }
        formatter.write_str(USAGE)
    }
}

fn is_an_option(argument: &OsStr) -> bool {
    argument.as_encoded_bytes().starts_with(b"-")
}

fn address_of(written: &str) -> Option<Address> {
    let (target, name) = written.split_once('.')?;
    (is_the_name_of_a_value(target) && is_the_name_of_a_value(name)).then(|| Address {
        target: target.to_owned(),
        name: name.to_owned(),
    })
}

fn rename_of(value: &OsStr) -> Option<Rename> {
    let (old, new) = value.to_str()?.split_once('=')?;
    Some(Rename {
        from: address_of(old)?,
        to: address_of(new)?,
    })
}

fn name_of(value: &OsStr) -> Option<String> {
    let name = value.to_str().filter(|name| is_the_name_of_a_value(name))?;
    Some(name.to_owned())
}

fn say_once(said: &mut bool, option: &'static str) -> Result<(), Failure> {
    if *said {
        return Err(Failure::Twice(option));
    }
    *said = true;
    Ok(())
}

fn generate_of(arguments: &[OsString]) -> Result<Generate, Failure> {
    let mut folder = None;
    let mut name = None;
    let mut answers = Answers::default();
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        if argument == NAME {
            let value = rest.next().ok_or(Failure::NoValue(NAME))?;
            if name.is_some() {
                return Err(Failure::Twice(NAME));
            }
            name = Some(name_of(value).ok_or_else(|| Failure::NoName(value.clone()))?);
        } else if argument == RENAME {
            let value = rest.next().ok_or(Failure::NoValue(RENAME))?;
            let rename = rename_of(value).ok_or_else(|| Failure::NoAddresses(value.clone()))?;
            answers.renames.push(rename);
        } else if argument == NO_RENAME {
            say_once(&mut answers.no_other_rename, NO_RENAME)?;
        } else if argument == DELETE {
            say_once(&mut answers.deletions, DELETE)?;
        } else if is_an_option(argument) {
            return Err(Failure::UnknownOption(GENERATE, argument.clone()));
        } else if folder.is_some() {
            return Err(Failure::SecondFolder(GENERATE, argument.clone()));
        } else {
            folder = Some(PathBuf::from(argument));
        }
    }
    Ok(Generate {
        folder: folder.unwrap_or_else(|| PathBuf::from(FOLDER_WHERE_IT_RUNS)),
        name,
        answers,
    })
}

fn give_once<T>(given: &mut Option<T>, (option, value): (&'static str, T)) -> Result<(), Failure> {
    match given.replace(value) {
        Some(_) => Err(Failure::Twice(option)),
        None => Ok(()),
    }
}

fn start_of(after: Option<&OsString>, environment: Option<&OsString>) -> Result<Start, Failure> {
    match (after, environment) {
        (Some(after), None) => Ok(Start::AfterAMigration(
            (after != NO_MIGRATION).then(|| after.to_string_lossy().into_owned()),
        )),
        (None, Some(name)) => Ok(Start::OfAnEnvironment(name.to_string_lossy().into_owned())),
        (Some(_), Some(_)) => Err(Failure::TwoStarts),
        (None, None) => Err(Failure::NoStart),
    }
}

fn plan_of(arguments: &[OsString]) -> Result<PlanOf, Failure> {
    let mut folder = None;
    let mut after = None;
    let mut environment = None;
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        if argument == AFTER {
            let value = rest.next().ok_or(Failure::NoValue(AFTER))?;
            give_once(&mut after, (AFTER, value))?;
        } else if argument == ENVIRONMENT {
            let value = rest.next().ok_or(Failure::NoValue(ENVIRONMENT))?;
            give_once(&mut environment, (ENVIRONMENT, value))?;
        } else if is_an_option(argument) {
            return Err(Failure::UnknownOption(PLAN, argument.clone()));
        } else if folder.is_some() {
            return Err(Failure::SecondFolder(PLAN, argument.clone()));
        } else {
            folder = Some(PathBuf::from(argument));
        }
    }
    Ok(PlanOf {
        folder: folder.unwrap_or_else(|| PathBuf::from(FOLDER_WHERE_IT_RUNS)),
        start: start_of(after, environment)?,
    })
}

pub fn command_of(arguments: &[OsString]) -> Result<Command, Failure> {
    match arguments {
        [] => Err(Failure::NoCommand),
        [command, rest @ ..] if command == CHECK => match rest {
            [] => Ok(Command::Check(PathBuf::from(FOLDER_WHERE_IT_RUNS))),
            [folder] if !is_an_option(folder) => Ok(Command::Check(PathBuf::from(folder))),
            _ => Err(Failure::ArgumentsOfCheck),
        },
        [command, rest @ ..] if command == GENERATE => generate_of(rest).map(Command::Generate),
        [command, rest @ ..] if command == PLAN => plan_of(rest).map(Command::Plan),
        [command, ..] => Err(Failure::UnknownCommand(command.clone())),
    }
}
