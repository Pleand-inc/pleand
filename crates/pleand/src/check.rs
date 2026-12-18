use std::path::Path;

use pleand_types::Provider;

use crate::comparison::comparison_without_changes;
use crate::stop::Stop;

fn result_line(files: usize, things: usize, migrations: usize) -> String {
    let of_files = if files == 1 {
        "file, which manages"
    } else {
        "files, which manage"
    };
    let of_things = if things == 1 { "thing" } else { "things" };
    let of_migrations = if migrations == 1 {
        "migration"
    } else {
        "migrations"
    };
    format!("checked {files} {of_files} {things} {of_things}, and {migrations} {of_migrations}")
}

pub fn checked(folder: &Path, providers: &[Provider]) -> Result<String, Stop> {
    let comparison = comparison_without_changes(folder, providers)?;
    Ok(result_line(
        comparison.files,
        comparison.things,
        comparison.history.count_of_the_migrations(),
    ))
}
