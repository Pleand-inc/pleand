use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use pleand_migrations::{FaultOfTheFolder, Folder, History, MigrationFile, NewFile, SNAPSHOT, SUM};
use pleand_syntax::printed;

use crate::fault::Fault;
use crate::project::FOLDER_OF_MIGRATIONS;
use crate::stop::Stop;

pub struct FolderOfMigrations {
    path: PathBuf,
}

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

pub fn printed_fault(folder: &Folder, fault: &FaultOfTheFolder) -> Stop {
    let bytes = folder.bytes_of(&fault.file);
    Stop::Faults(vec![printed(fault, &shown(&fault.file), bytes)])
}

pub fn history_in(folder: &Folder) -> Result<History, Stop> {
    History::of(folder).map_err(|fault| printed_fault(folder, &fault))
}

impl FolderOfMigrations {
    pub fn of(project: &Path) -> Self {
        Self {
            path: project.join(FOLDER_OF_MIGRATIONS),
        }
    }

    fn names(&self) -> io::Result<Vec<OsString>> {
        let Some(listing) = unless_it_is_not_there(fs::read_dir(&self.path))? else {
            return Ok(Vec::new());
        };
        listing
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect()
    }

    fn migration(&self, file: &OsString) -> Result<Option<MigrationFile>, Stop> {
        let shown_name = file.to_string_lossy();
        let Some(name) = shown_name.strip_suffix(MigrationFile::ENDING) else {
            return Ok(None);
        };
        let bytes = fs::read(self.path.join(file))
            .map_err(|cause| Stop::at(&shown(&shown_name), &Fault::FileNotRead(cause)))?;
        Ok(Some(MigrationFile {
            name: name.to_owned(),
            bytes,
        }))
    }

    fn file(&self, name: &str) -> Result<Option<Vec<u8>>, Stop> {
        unless_it_is_not_there(fs::read(self.path.join(name)))
            .map_err(|cause| Stop::at(&shown(name), &Fault::FileNotRead(cause)))
    }

    pub fn read(&self) -> Result<Folder, Stop> {
        let names = self
            .names()
            .map_err(|cause| Stop::at(FOLDER_OF_MIGRATIONS, &Fault::FolderNotRead(cause)))?;
        let mut migrations = Vec::new();
        for name in &names {
            migrations.extend(self.migration(name)?);
        }
        Ok(Folder {
            migrations,
            snapshot: self.file(SNAPSHOT)?,
            sum: self.file(SUM)?,
        })
    }

    pub fn write(&self, files: &[NewFile; 3]) -> Result<String, Stop> {
        fs::create_dir_all(&self.path)
            .map_err(|cause| Stop::at(FOLDER_OF_MIGRATIONS, &Fault::FolderNotMade(cause)))?;
        let [migration, snapshot, sum] = files;
        self.written(migration, File::create_new)?;
        self.written(snapshot, File::create)?;
        self.written(sum, File::create)?;
        Ok(shown(&migration.name))
    }

    fn written(&self, file: &NewFile, open: fn(PathBuf) -> io::Result<File>) -> Result<(), Stop> {
        open(self.path.join(&file.name))
            .and_then(|mut opened| opened.write_all(file.text.as_bytes()))
            .map_err(|cause| Stop::at(&shown(&file.name), &Fault::FileNotWritten(cause)))
    }
}
