use std::fmt;
use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};

pub const PROJECT_FILE: &str = "project.pleand";

pub const MAIN_FILE: &str = "main.pleand";

pub const FOLDER_OF_MIGRATIONS: &str = "migrations";

const ENDING_OF_A_FILE: &[u8] = b".pleand";

const START_OF_A_HIDDEN_NAME: &[u8] = b".";

pub enum Failure {
    NoFolder(PathBuf),
    NoProjectFile(PathBuf),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFolder(path) => write!(formatter, "error: `{}` is no folder", path.display()),
            Self::NoProjectFile(folder) => write!(
                formatter,
                "error: the folder `{}` holds no `{PROJECT_FILE}`",
                folder.display()
            ),
        }
    }
}

pub enum Found {
    File,
    FolderNotRead(io::Error),
}

pub struct Entry {
    pub relative: PathBuf,
    pub found: Found,
}

impl Entry {
    fn file(relative: &Path) -> Self {
        Self {
            relative: relative.to_owned(),
            found: Found::File,
        }
    }

    fn folder_not_read(relative: &Path, cause: io::Error) -> Self {
        Self {
            relative: relative.to_owned(),
            found: Found::FolderNotRead(cause),
        }
    }
}

fn is_skipped_folder(relative: &Path) -> bool {
    relative == Path::new(FOLDER_OF_MIGRATIONS)
        || relative
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().starts_with(START_OF_A_HIDDEN_NAME))
}

fn is_a_file_of_the_project(relative: &Path) -> bool {
    relative
        .as_os_str()
        .as_encoded_bytes()
        .ends_with(ENDING_OF_A_FILE)
}

fn entries_at(project: &Path, relative: &Path, entry: &DirEntry) -> Vec<Entry> {
    match entry.file_type() {
        Err(cause) => vec![Entry::folder_not_read(
            relative.parent().unwrap_or(relative),
            cause,
        )],
        Ok(kind) if kind.is_dir() && !is_skipped_folder(relative) => {
            entries_below(project, relative)
        }
        Ok(kind) if kind.is_file() && is_a_file_of_the_project(relative) => {
            vec![Entry::file(relative)]
        }
        Ok(_) => Vec::new(),
    }
}

fn entries_below(project: &Path, below: &Path) -> Vec<Entry> {
    match fs::read_dir(project.join(below)) {
        Err(cause) => vec![Entry::folder_not_read(below, cause)],
        Ok(listing) => listing
            .flat_map(|entry| match entry {
                Err(cause) => vec![Entry::folder_not_read(below, cause)],
                Ok(entry) => entries_at(project, &below.join(entry.file_name()), &entry),
            })
            .collect(),
    }
}

pub fn entries_of(folder: &Path) -> Result<Vec<Entry>, Failure> {
    if !folder.is_dir() {
        return Err(Failure::NoFolder(folder.to_owned()));
    }
    if !folder.join(PROJECT_FILE).is_file() {
        return Err(Failure::NoProjectFile(folder.to_owned()));
    }
    let mut entries = entries_below(folder, Path::new(""));
    entries.sort_by(|one, other| one.relative.cmp(&other.relative));
    Ok(entries)
}

#[must_use]
pub fn shown(relative: &Path) -> String {
    let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
    if parts.is_empty() {
        String::from(".")
    } else {
        parts.join("/")
    }
}
