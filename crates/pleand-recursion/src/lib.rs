mod checker;
mod fault;
mod functions;
mod parts;
mod types;

pub use fault::{Fault, Problem};

use pleand_names::{Names, ProjectFile};
use pleand_syntax::Item;

use checker::Checker;

#[must_use]
pub fn faults_of(files: &[ProjectFile], names: Names) -> Vec<Fault> {
    let mut checker = Checker::new(names);
    checker.types_in_their_own_parameters(files);
    for file in files {
        checker.file.clone_from(&file.path);
        for item in &file.tree.items {
            if let Item::Function(function) = item {
                checker.function(function);
            }
        }
    }
    checker.finish()
}
