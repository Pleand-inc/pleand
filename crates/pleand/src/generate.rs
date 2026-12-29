use std::path::{Path, PathBuf};

use pleand_migrations::{Answers, Operation, Questions, RefusedRename};
use pleand_project::{MissingAnswers, NameOfAMigration, NewMigration, NextMigration};

use crate::comparison::ComparisonOfAFolder;
use crate::migrations::write_the_migration;
use crate::stop::Stop;

const MOST_ADDRESSES_IN_A_MESSAGE: usize = 10;

const NOTHING_TO_WRITE: &str = "nothing to write: the migrations hold the state of the project";

const KINDS: [&str; 4] = ["rename", "make", "change", "delete"];

pub struct Generate {
    pub folder: PathBuf,
    pub name: Option<NameOfAMigration>,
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

fn missing(
    MissingAnswers {
        needs_a_name,
        questions,
    }: &MissingAnswers,
) -> Stop {
    let mut lines = vec![String::from(
        "error: nothing was written, because answers are missing",
    )];
    if *needs_a_name {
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

fn written(
    folder: &Path,
    NewMigration { migration, files }: &NewMigration,
) -> Result<String, Stop> {
    write_the_migration(folder, files)?;
    let [file, ..] = files;
    Ok(format!(
        "wrote {}: {}",
        file.name,
        counts_of(&migration.operations)
    ))
}

pub fn generated(command: &Generate) -> Result<String, Stop> {
    let ComparisonOfAFolder { comparison, .. } = ComparisonOfAFolder::read(&command.folder)?;
    match comparison.next_migration(command.name.as_ref(), &command.answers) {
        NextMigration::Refused(renames) => Err(refused(&renames)),
        NextMigration::AnswersMissing(answers) => Err(missing(&answers)),
        NextMigration::NothingDiffers => Ok(NOTHING_TO_WRITE.to_owned()),
        NextMigration::Written(migration) => written(&command.folder, &migration),
    }
}
