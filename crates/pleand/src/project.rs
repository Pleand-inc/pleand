use std::fmt;
use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};

use pleand_project::{
    is_a_file_of_the_state, is_a_folder_of_the_state, Fault, Texts, PROJECT_FILE,
};

use crate::not_done::NotDone;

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

struct Entry {
    relative: PathBuf,
    found: Result<(), NotDone>,
}

impl Entry {
    fn file(relative: &Path) -> Self {
        Self {
            relative: relative.to_owned(),
            found: Ok(()),
        }
    }

    fn folder_not_read(relative: &Path, cause: io::Error) -> Self {
        Self {
            relative: relative.to_owned(),
            found: Err(NotDone::FolderNotRead(cause)),
        }
    }
}

fn shown(relative: &Path) -> String {
    let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
    if parts.is_empty() {
        String::from(".")
    } else {
        parts.join("/")
    }
}

fn entries_at(project: &Path, relative: &Path, entry: &DirEntry) -> Vec<Entry> {
    match entry.file_type() {
        Err(cause) => vec![Entry::folder_not_read(
            relative.parent().unwrap_or(relative),
            cause,
        )],
        Ok(kind) if kind.is_dir() && is_a_folder_of_the_state(&shown(relative)) => {
            entries_below(project, relative)
        }
        Ok(kind) if kind.is_file() && is_a_file_of_the_state(&shown(relative)) => {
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

pub fn files_of(folder: &Path) -> Result<(Texts, Vec<Fault>), Failure> {
    if !folder.is_dir() {
        return Err(Failure::NoFolder(folder.to_owned()));
    }
    if !folder.join(PROJECT_FILE).is_file() {
        return Err(Failure::NoProjectFile(folder.to_owned()));
    }
    let mut texts = Texts::new();
    let mut not_read = Vec::new();
    for Entry { relative, found } in entries_below(folder, Path::new("")) {
        let path = shown(&relative);
        let bytes =
            found.and_then(|()| fs::read(folder.join(&relative)).map_err(NotDone::FileNotRead));
        match bytes {
            Ok(bytes) => {
                texts.insert(path, bytes);
            }
            Err(not_done) => not_read.push(Fault::of_a_file(&path, &not_done)),
        }
    }
    Ok((texts, not_read))
}
