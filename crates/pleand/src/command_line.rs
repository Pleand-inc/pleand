use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

const USAGE: &str = "usage: pleand <command>

commands:
  check [<folder>]  checks the text of the project in <folder>, or in the folder where it runs
";

const CHECK: &str = "check";

const FOLDER_WHERE_IT_RUNS: &str = ".";

pub enum Failure {
    NoCommand,
    UnknownCommand(OsString),
    ArgumentsOfCheck,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCommand | Self::ArgumentsOfCheck => formatter.write_str(USAGE),
            Self::UnknownCommand(command) => write!(
                formatter,
                "error: `{}` is no command of this version\n{USAGE}",
                command.to_string_lossy()
            ),
        }
    }
}

fn is_an_option(argument: &OsString) -> bool {
    argument.as_encoded_bytes().starts_with(b"-")
}

pub fn folder_to_check(arguments: &[OsString]) -> Result<PathBuf, Failure> {
    match arguments {
        [] => Err(Failure::NoCommand),
        [command, rest @ ..] if command == CHECK => match rest {
            [] => Ok(PathBuf::from(FOLDER_WHERE_IT_RUNS)),
            [folder] if !is_an_option(folder) => Ok(PathBuf::from(folder)),
            _ => Err(Failure::ArgumentsOfCheck),
        },
        [command, ..] => Err(Failure::UnknownCommand(command.clone())),
    }
}
