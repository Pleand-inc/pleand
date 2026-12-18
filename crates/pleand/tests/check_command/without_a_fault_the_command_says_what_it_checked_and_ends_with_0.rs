use std::path::Path;

use crate::helpers::{checked, run};

#[test]
fn the_example_project() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(
        run(&repository, &["check", "examples/shop"]),
        checked("2 files")
    );
}
