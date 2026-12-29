use std::path::Path;

use crate::comparison::ComparisonOfAFolder;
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

pub fn checked(folder: &Path) -> Result<String, Stop> {
    let of_the_folder = ComparisonOfAFolder::read(folder)?;
    let comparison = of_the_folder.without_changes()?;
    Ok(result_line(
        of_the_folder.files,
        comparison.things().len(),
        comparison.count_of_the_migrations(),
    ))
}
