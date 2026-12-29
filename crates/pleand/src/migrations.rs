use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use pleand_migrations::{MigrationFile, NewFile, SNAPSHOT, SUM};
use pleand_project::{Texts, FOLDER_OF_MIGRATIONS};

use crate::not_done::NotDone;
use crate::stop::Stop;

fn shown(file: &str) -> String {
    format!("{FOLDER_OF_MIGRATIONS}/{file}")
}

fn unless_it_is_not_there<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(found) => Ok(Some(found)),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(None),
        Err(cause) => Err(cause),
    }
}

fn names_in(folder: &Path) -> io::Result<Vec<OsString>> {
    let Some(listing) = unless_it_is_not_there(fs::read_dir(folder))? else {
        return Ok(Vec::new());
    };
    listing
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect()
}

pub fn add_the_migrations(texts: &mut Texts, project: &Path) -> Result<(), Stop> {
    let folder = project.join(FOLDER_OF_MIGRATIONS);
    let names = names_in(&folder)
        .map_err(|cause| Stop::at(FOLDER_OF_MIGRATIONS, &NotDone::FolderNotRead(cause)))?;
    for file in names {
        let path = shown(&file.to_string_lossy());
        if path.ends_with(MigrationFile::ENDING) {
            let bytes = fs::read(folder.join(file))
                .map_err(|cause| Stop::at(&path, &NotDone::FileNotRead(cause)))?;
            texts.insert(path, bytes);
        }
    }
    for file in [SNAPSHOT, SUM] {
        let path = shown(file);
        let bytes = unless_it_is_not_there(fs::read(folder.join(file)))
            .map_err(|cause| Stop::at(&path, &NotDone::FileNotRead(cause)))?;
        texts.extend(bytes.map(|bytes| (path, bytes)));
    }
    Ok(())
}

fn write_one(
    project: &Path,
    file: &NewFile,
    open: fn(PathBuf) -> io::Result<File>,
) -> Result<(), Stop> {
    open(project.join(&file.name))
        .and_then(|mut opened| opened.write_all(file.text.as_bytes()))
        .map_err(|cause| Stop::at(&file.name, &NotDone::FileNotWritten(cause)))
}

pub fn write_the_migration(project: &Path, files: &[NewFile; 3]) -> Result<(), Stop> {
    fs::create_dir_all(project.join(FOLDER_OF_MIGRATIONS))
        .map_err(|cause| Stop::at(FOLDER_OF_MIGRATIONS, &NotDone::FolderNotMade(cause)))?;
    let [migration, snapshot, sum] = files;
    write_one(project, migration, File::create_new)?;
    write_one(project, snapshot, File::create)?;
    write_one(project, sum, File::create)
}
