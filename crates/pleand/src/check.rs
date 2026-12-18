use std::fs;
use std::io;
use std::panic;
use std::path::Path;
use std::thread;

use pleand_syntax::{printed, read, File};

use crate::fault::Fault;
use crate::placement::{first_misplaced, Place};
use crate::project::{self, entries_of, shown, Entry, Found};

const STACK_OF_THE_READER: usize = 16 * 1024 * 1024;

pub struct Outcome {
    pub files: usize,
    pub faults: Vec<String>,
}

type Reading = (Result<File, pleand_syntax::Fault>, Vec<u8>);

fn reading_of(bytes: Vec<u8>) -> io::Result<Reading> {
    let reader = thread::Builder::new()
        .stack_size(STACK_OF_THE_READER)
        .spawn(move || (read(&bytes), bytes))?;
    Ok(reader
        .join()
        .unwrap_or_else(|stop| panic::resume_unwind(stop)))
}

fn fault_of_the_text(path: &Path, place: Place) -> Option<(Fault, Vec<u8>)> {
    let reading = fs::read(path).and_then(reading_of);
    let (tree, bytes) = match reading {
        Ok(reading) => reading,
        Err(cause) => return Some((Fault::FileNotRead(cause), Vec::new())),
    };
    let fault = match tree {
        Err(fault) => Some(Fault::Text(fault)),
        Ok(file) => first_misplaced(&file, place)
            .map(|(misplaced, span)| Fault::Misplaced { misplaced, span }),
    };
    fault.map(|fault| (fault, bytes))
}

fn printed_fault(folder: &Path, entry: Entry) -> Option<String> {
    let (fault, bytes) = match entry.found {
        Found::FolderNotRead(cause) => (Fault::FolderNotRead(cause), Vec::new()),
        Found::File => {
            fault_of_the_text(&folder.join(&entry.relative), Place::of(&entry.relative))?
        }
    };
    Some(printed(&fault, &shown(&entry.relative), &bytes))
}

pub fn outcome_of(folder: &Path) -> Result<Outcome, project::Failure> {
    let entries = entries_of(folder)?;
    let files = entries
        .iter()
        .filter(|entry| matches!(entry.found, Found::File))
        .count();
    let faults = entries
        .into_iter()
        .filter_map(|entry| printed_fault(folder, entry))
        .collect();
    Ok(Outcome { files, faults })
}
