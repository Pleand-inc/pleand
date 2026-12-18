mod calls;
mod cases;
mod checker;
mod declared;
mod expressions;
mod fault;
mod items;
mod patterns;
mod provider;
mod requirements;
mod solve;
mod types;
mod witness;
mod writable;
mod written;

pub use fault::{Fault, Problem};
pub use provider::{Field, Kind, Presence, Provider, TypeOfAField, TypeOfAProvider};

use pleand_names::{Names, ProjectFile};

use checker::Checker;

#[must_use]
pub fn faults_of(files: &[ProjectFile], names: Names, providers: &[Provider]) -> Vec<Fault> {
    let files: Vec<&ProjectFile> = files.iter().collect();
    let mut checker = Checker::new(names);
    checker.providers(providers);
    for file in &files {
        checker.names_of_the_types(file);
    }
    for file in &files {
        checker.file.clone_from(&file.path);
        checker.declarations(&file.tree);
    }
    checker.types_without_a_value(&files);
    checker.items(&files);
    checker.finish()
}
