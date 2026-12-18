use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io;
use std::panic;
use std::path::Path;
use std::thread;

use pleand_evaluation::{Limits, Program};
use pleand_names::{names_of, ProjectFile};
use pleand_state::things_of;
use pleand_syntax::{printed, read, File, Placed};
use pleand_types::Provider;

use crate::fault::Fault;
use crate::placement::{first_misplaced, Place};
use crate::project::{self, entries_of, shown, Entry, Found, PROJECT_FILE};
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
                    "error: the names, the types, the recursion, the values, the references and the environments could not be checked: {cause}"
                )
            }
        }
    }
}

pub enum Outcome {
    Checked { files: usize, things: usize },
    Faulty(Vec<String>),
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

fn each_printed<F: Placed>(
    faults: &[F],
    file_of: impl Fn(&F) -> &str,
    texts: &HashMap<String, Vec<u8>>,
) -> Vec<String> {
    faults
        .iter()
        .map(|fault| {
            let file = file_of(fault);
            let bytes = texts.get(file).map_or(&[][..], Vec::as_slice);
            printed(fault, file, bytes)
        })
        .collect()
}

fn count_of_the_things(
    files: &[ProjectFile],
    providers: &[Provider],
    texts: &HashMap<String, Vec<u8>>,
) -> Result<usize, Vec<String>> {
    let names = names_of(files, &names_of_the_types(providers))
        .map_err(|faults| each_printed(&faults, |fault| &fault.file, texts))?;
    let of_the_types = pleand_types::faults_of(files, names.clone(), providers);
    if !of_the_types.is_empty() {
        return Err(each_printed(&of_the_types, |fault| &fault.file, texts));
    }
    let of_the_recursion = pleand_recursion::faults_of(files, names.clone());
    if !of_the_recursion.is_empty() {
        return Err(each_printed(&of_the_recursion, |fault| &fault.file, texts));
    }
    let state = Program::of(files, names, providers)
        .evaluated(Limits::OF_A_PROJECT)
        .map_err(|faults| each_printed(&faults, |fault| &fault.file, texts))?;
    let things = things_of(state, PROJECT_FILE)
        .map_err(|faults| each_printed(&faults, |fault| &fault.file, texts))?;
    Ok(things.len())
}

fn count_of_the_things_of_the_texts(
    texts: Vec<Text>,
    providers: &[Provider],
) -> io::Result<Result<usize, Vec<String>>> {
    let mut files = Vec::new();
    let mut bytes = HashMap::new();
    for text in texts {
        bytes.insert(text.file.path.clone(), text.bytes);
        files.push(text.file);
    }
    on_the_stack_of_a_check(|| count_of_the_things(&files, providers, &bytes))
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
    if !faults.is_empty() {
        return Ok(Outcome::Faulty(faults));
    }
    let things =
        count_of_the_things_of_the_texts(texts, providers).map_err(Failure::MeaningNotChecked)?;
    Ok(match things {
        Ok(things) => Outcome::Checked { files, things },
        Err(faults) => Outcome::Faulty(faults),
    })
}
