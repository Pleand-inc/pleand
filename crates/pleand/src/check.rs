use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io;
use std::panic;
use std::path::Path;
use std::thread;

use pleand_names::{names_of, ProjectFile};
use pleand_syntax::{printed, read, File};
use pleand_types::Provider;

use crate::fault::Fault;
use crate::placement::{first_misplaced, Place};
use crate::project::{self, entries_of, shown, Entry, Found};
use crate::providers::names_of_the_types;

const STACK_OF_A_CHECK: usize = 16 * 1024 * 1024;

pub enum Failure {
    Project(project::Failure),
    MeaningNotChecked(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project(failure) => write!(formatter, "{failure}"),
            Self::MeaningNotChecked(cause) => {
                write!(
                    formatter,
                    "error: the names, the types and the recursion could not be checked: {cause}"
                )
            }
        }
    }
}

pub struct Outcome {
    pub files: usize,
    pub faults: Vec<String>,
}

struct Text {
    file: ProjectFile,
    bytes: Vec<u8>,
}

fn on_the_stack_of_a_check<T: Send>(work: impl FnOnce() -> T + Send) -> io::Result<T> {
    thread::scope(|scope| {
        let worker = thread::Builder::new()
            .stack_size(STACK_OF_A_CHECK)
            .spawn_scoped(scope, work)?;
        Ok(worker
            .join()
            .unwrap_or_else(|stop| panic::resume_unwind(stop)))
    })
}

fn checked_tree(path: &Path, place: Place) -> Result<(File, Vec<u8>), (Fault, Vec<u8>)> {
    let bytes = fs::read(path).map_err(|cause| (Fault::FileNotRead(cause), Vec::new()))?;
    let tree = match on_the_stack_of_a_check(|| read(&bytes)) {
        Err(cause) => return Err((Fault::FileNotRead(cause), Vec::new())),
        Ok(Err(fault)) => return Err((Fault::Text(fault), bytes)),
        Ok(Ok(tree)) => tree,
    };
    match first_misplaced(&tree, place) {
        Some((misplaced, span)) => Err((Fault::Misplaced { misplaced, span }, bytes)),
        None => Ok((tree, bytes)),
    }
}

fn text_of(folder: &Path, entry: Entry) -> Result<Text, String> {
    let path = shown(&entry.relative);
    let checked = match entry.found {
        Found::FolderNotRead(cause) => Err((Fault::FolderNotRead(cause), Vec::new())),
        Found::File => checked_tree(&folder.join(&entry.relative), Place::of(&entry.relative)),
    };
    match checked {
        Ok((tree, bytes)) => Ok(Text {
            file: ProjectFile { path, tree },
            bytes,
        }),
        Err((fault, bytes)) => Err(printed(&fault, &path, &bytes)),
    }
}

fn faults_of_what_the_files_mean(
    texts: Vec<Text>,
    providers: &[Provider],
) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    let mut bytes = HashMap::new();
    for text in texts {
        bytes.insert(text.file.path.clone(), text.bytes);
        files.push(text.file);
    }
    let text_of = |file: &str| bytes.get(file).map_or(&[][..], Vec::as_slice);
    on_the_stack_of_a_check(|| {
        let names = match names_of(&files, &names_of_the_types(providers)) {
            Ok(names) => names,
            Err(faults) => {
                return faults
                    .iter()
                    .map(|fault| printed(fault, &fault.file, text_of(&fault.file)))
                    .collect();
            }
        };
        let faults = pleand_types::faults_of(&files, names.clone(), providers);
        if !faults.is_empty() {
            return faults
                .iter()
                .map(|fault| printed(fault, &fault.file, text_of(&fault.file)))
                .collect();
        }
        pleand_recursion::faults_of(&files, names)
            .iter()
            .map(|fault| printed(fault, &fault.file, text_of(&fault.file)))
            .collect()
    })
}

pub fn outcome_of(folder: &Path, providers: &[Provider]) -> Result<Outcome, Failure> {
    let entries = entries_of(folder).map_err(Failure::Project)?;
    let files = entries
        .iter()
        .filter(|entry| matches!(entry.found, Found::File))
        .count();
    let mut texts = Vec::new();
    let mut faults = Vec::new();
    for entry in entries {
        match text_of(folder, entry) {
            Ok(text) => texts.push(text),
            Err(fault) => faults.push(fault),
        }
    }
    if faults.is_empty() {
        faults =
            faults_of_what_the_files_mean(texts, providers).map_err(Failure::MeaningNotChecked)?;
    }
    Ok(Outcome { files, faults })
}
