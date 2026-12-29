#![cfg(test)]

mod in_a_folder;

pub use in_a_folder::*;

pub const USAGE: &str = "usage: pleand <command>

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

pub fn lines(lines: &[&str]) -> String {
    lines.iter().flat_map(|line| [line, "\n"]).collect()
}

pub fn said(line: &str) -> Run {
    Run {
        status: Some(0),
        out: format!("{line}\n"),
        err: String::new(),
    }
}

pub fn refused(err: &str) -> Run {
    Run {
        status: Some(2),
        out: String::new(),
        err: err.to_owned(),
    }
}

pub fn not_as_it_was_written(file: &str) -> String {
    lines(&[
        "error: the file is not as `pleand generate` wrote it. Give the folder `migrations` the files that git has, take out of it the files that git does not have, and run `pleand generate` again",
        &format!(" --> migrations/{file}"),
    ])
}
