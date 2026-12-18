mod built_in;
mod checker;
mod circles;
mod fault;
mod graph;
mod meaning;
mod paths;
mod project;
mod top;
mod walk;

pub use built_in::{BuiltIn, BuiltInFunction, BuiltInType, BuiltInVariant};
pub use fault::{Fault, Problem};
pub use graph::groups_with_those_they_use_first;
pub use meaning::{Meaning, Names};
pub use project::{ProjectFile, Provider};

use checker::Checker;
use project::Project;

pub fn names_of(files: &[ProjectFile], providers: &[Provider]) -> Result<Names, Vec<Fault>> {
    let mut files: Vec<&ProjectFile> = files.iter().collect();
    files.sort_by(|one, other| one.path.cmp(&other.path));
    let (project, faults) = Project::of(&files, providers);
    let mut checker = Checker::new(project, faults);
    for (index, file) in files.iter().enumerate() {
        checker.file(index, &file.tree);
    }
    checker.finish()
}
