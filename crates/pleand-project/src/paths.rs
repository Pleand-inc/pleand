use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::Path;

use pleand_migrations::{Folder, MigrationFile, SNAPSHOT, SUM};

pub type Texts = BTreeMap<String, Vec<u8>>;

pub const PROJECT_FILE: &str = "project.pleand";

pub(crate) const MAIN_FILE: &str = "main.pleand";

pub const FOLDER_OF_MIGRATIONS: &str = "migrations";

const ENDING_OF_A_FILE: &str = ".pleand";

const START_OF_A_HIDDEN_NAME: char = '.';

const BETWEEN_TWO_PARTS: char = '/';

fn last_part(path: &str) -> &str {
    path.rsplit_once(BETWEEN_TWO_PARTS)
        .map_or(path, |(_, last)| last)
}

fn folders_above(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices(BETWEEN_TWO_PARTS)
        .filter_map(|(end, _)| path.get(..end))
}

#[must_use]
pub fn is_a_folder_of_the_state(path: &str) -> bool {
    path != FOLDER_OF_MIGRATIONS && !last_part(path).starts_with(START_OF_A_HIDDEN_NAME)
}

#[must_use]
pub fn is_a_file_of_the_state(path: &str) -> bool {
    path.ends_with(ENDING_OF_A_FILE) && folders_above(path).all(is_a_folder_of_the_state)
}

pub(crate) fn is_a_path_of_no_file(path: &str) -> bool {
    path.split(BETWEEN_TWO_PARTS)
        .any(|part| ["", ".", ".."].contains(&part))
}

pub(crate) fn order_of_the_paths(one: &str, other: &str) -> Ordering {
    Path::new(one).cmp(Path::new(other))
}

pub(crate) fn path_in_the_migrations(file: &str) -> String {
    format!("{FOLDER_OF_MIGRATIONS}{BETWEEN_TWO_PARTS}{file}")
}

fn name_in_the_migrations(path: &str) -> Option<&str> {
    let (folder, file) = path.split_once(BETWEEN_TWO_PARTS)?;
    (folder == FOLDER_OF_MIGRATIONS && !file.contains(BETWEEN_TWO_PARTS)).then_some(file)
}

pub(crate) fn migrations_in(texts: &Texts) -> Folder {
    let mut folder = Folder::default();
    for (path, bytes) in texts {
        match name_in_the_migrations(path) {
            None => {}
            Some(SNAPSHOT) => folder.snapshot = Some(bytes.clone()),
            Some(SUM) => folder.sum = Some(bytes.clone()),
            Some(file) => {
                let name = file.strip_suffix(MigrationFile::ENDING);
                folder.migrations.extend(name.map(|name| MigrationFile {
                    name: name.to_owned(),
                    bytes: bytes.clone(),
                }));
            }
        }
    }
    folder
}
