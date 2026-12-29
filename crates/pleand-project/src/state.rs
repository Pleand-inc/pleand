use pleand_evaluation::{Limits, Program};
use pleand_names::{names_of, ProjectFile};
use pleand_state::{project_of, Project};
use pleand_syntax::{read, File, Placed};

use crate::fault::{Fault, Problem};
use crate::paths::{
    is_a_file_of_the_state, is_a_path_of_no_file, order_of_the_paths, Texts, PROJECT_FILE,
};
use crate::placement::{first_misplaced, Place};
use crate::providers::{names_of_the_types, providers};

fn tree_of(path: &str, bytes: &[u8]) -> Result<File, Fault> {
    let tree = read(bytes).map_err(|fault| Fault::of(path, &fault))?;
    match first_misplaced(&tree, Place::of(path)) {
        Some((misplaced, span)) => Err(Fault {
            span: Some(span),
            ..Fault::of_a_file(path, &misplaced)
        }),
        None => Ok(tree),
    }
}

fn each_as_a_fault<F: Placed>(faults: &[F], file_of: impl Fn(&F) -> &str) -> Vec<Fault> {
    faults
        .iter()
        .map(|fault| Fault::of(file_of(fault), fault))
        .collect()
}

fn state_of(files: &[ProjectFile]) -> Result<Project, Vec<Fault>> {
    let providers = providers();
    let names = names_of(files, &names_of_the_types(&providers))
        .map_err(|faults| each_as_a_fault(&faults, |fault| &fault.file))?;
    let of_the_types = pleand_types::faults_of(files, names.clone(), &providers);
    if !of_the_types.is_empty() {
        return Err(each_as_a_fault(&of_the_types, |fault| &fault.file));
    }
    let of_the_recursion = pleand_recursion::faults_of(files, names.clone());
    if !of_the_recursion.is_empty() {
        return Err(each_as_a_fault(&of_the_recursion, |fault| &fault.file));
    }
    let values = Program::of(files, names, &providers)
        .evaluated(Limits::OF_A_PROJECT)
        .map_err(|faults| each_as_a_fault(&faults, |fault| &fault.file))?;
    project_of(values, PROJECT_FILE).map_err(|faults| each_as_a_fault(&faults, |fault| &fault.file))
}

pub fn state_in(texts: &Texts, not_read: Vec<Fault>) -> Result<Project, Vec<Fault>> {
    let mut faults = not_read;
    let mut files = Vec::new();
    for (path, bytes) in texts {
        if is_a_path_of_no_file(path) {
            faults.push(Fault::of_a_file(path, &Problem::PathOfNoFile));
        } else if is_a_file_of_the_state(path) {
            match tree_of(path, bytes) {
                Ok(tree) => files.push(ProjectFile {
                    path: path.clone(),
                    tree,
                }),
                Err(fault) => faults.push(fault),
            }
        }
    }
    if !faults.is_empty() {
        faults.sort_by(|one, other| order_of_the_paths(&one.file, &other.file));
        return Err(faults);
    }
    files.sort_by(|one, other| order_of_the_paths(&one.path, &other.path));
    state_of(&files)
}
