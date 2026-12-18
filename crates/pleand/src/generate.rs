use std::path::PathBuf;

use pleand_migrations::{Answers, Migration, Open, Operation, Questions, RefusedRename};
use pleand_types::Provider;

use crate::comparison::{comparison_of, Comparison};
use crate::migrations::FolderOfMigrations;
use crate::stop::Stop;

const MOST_ADDRESSES_IN_A_MESSAGE: usize = 10;

const NOTHING_TO_WRITE: &str = "nothing to write: the migrations hold the state of the project";

const KINDS: [&str; 4] = ["rename", "make", "change", "delete"];

pub struct Generate {
    pub folder: PathBuf,
    pub name: Option<String>,
    pub answers: Answers,
}

fn refused(renames: &[RefusedRename]) -> Stop {
    Stop::Faults(
        renames
            .iter()
            .map(|rename| format!("error: {rename}\n"))
            .collect(),
    )
}

fn deletions_in_short(questions: &Questions) -> String {
    let mut named: Vec<String> = questions
        .deletions
        .iter()
        .take(MOST_ADDRESSES_IN_A_MESSAGE)
        .map(|address| format!("`{address}`"))
        .collect();
    let others = questions.deletions.len() - named.len();
    if others > 0 {
        named.push(format!("{others} more"));
    }
    match named.split_last() {
        Some((last, before)) if !before.is_empty() => format!("{} and {last}", before.join(", ")),
        Some((only, _)) => only.clone(),
        None => String::new(),
    }
}

fn missing(is_without_a_name: bool, questions: &Questions) -> Stop {
    let mut lines = vec![String::from(
        "error: nothing was written, because answers are missing",
    )];
    if is_without_a_name {
        lines.push(String::from(
            "  --name <name>: the name of the migration, such as `first`",
        ));
    }
    if !questions.deletions.is_empty() {
        lines.push(format!(
            "  --delete: deletes {}",
            deletions_in_short(questions)
        ));
    }
    for rename in &questions.renames {
        lines.push(format!(
            "  --rename {}={}: the first is gone, and the second is new and equal to it",
            rename.from, rename.to
        ));
    }
    if !questions.renames.is_empty() {
        lines.push(String::from(
            "  --no-rename: each such pair without a `--rename` is two things, and the first is deleted, which needs `--delete` too",
        ));
    }
    lines.push(String::new());
    Stop::AnswersMissing(lines.join("\n"))
}

fn kind_of(operation: &Operation) -> &'static str {
    match operation {
        Operation::Rename { .. } => "rename",
        Operation::Create(_) => "make",
        Operation::Update { .. } => "change",
        Operation::Delete(_) => "delete",
    }
}

fn counts_of(operations: &[Operation]) -> String {
    let counts: Vec<String> = KINDS
        .into_iter()
        .map(|kind| {
            let of_the_kind = operations.iter().filter(|one| kind_of(one) == kind);
            (kind, of_the_kind.count())
        })
        .filter(|(_, count)| *count > 0)
        .map(|(kind, count)| format!("{count} to {kind}"))
        .collect();
    counts.join(", ")
}

fn written(command: &Generate, migration: &Migration, after: &Comparison) -> Result<String, Stop> {
    let files = after.history.files_with(migration, &after.difference);
    let path = FolderOfMigrations::of(&command.folder).write(&files)?;
    Ok(format!(
        "wrote {path}: {}",
        counts_of(&migration.operations)
    ))
}

pub fn generated(command: &Generate, providers: &[Provider]) -> Result<String, Stop> {
    let comparison = comparison_of(&command.folder, providers)?;
    match (
        comparison.difference.operations(&command.answers),
        &command.name,
    ) {
        (Err(Open::Refused(renames)), _) => Err(refused(&renames)),
        (Err(Open::Questions(questions)), name) => Err(missing(name.is_none(), &questions)),
        (Ok(operations), _) if operations.is_empty() => Ok(NOTHING_TO_WRITE.to_owned()),
        (Ok(_), None) => Err(missing(true, &Questions::default())),
        (Ok(operations), Some(name)) => {
            let migration = Migration {
                name: comparison.history.name_of_the_next(name),
                operations,
            };
            written(command, &migration, &comparison)
        }
    }
}
