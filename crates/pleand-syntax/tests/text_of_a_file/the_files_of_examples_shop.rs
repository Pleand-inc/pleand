use std::fs;

use pleand_syntax::{read, Item};

fn items_of_the_example(file: &str) -> Vec<Item> {
    let path = format!("{}/../../examples/shop/{file}", env!("CARGO_MANIFEST_DIR"));
    read(&fs::read(path).unwrap()).unwrap().items
}

#[test]
fn main_pleand_is_read_without_a_fault() {
    assert_eq!(items_of_the_example("main.pleand").len(), 7);
}

#[test]
fn project_pleand_is_read_without_a_fault() {
    assert_eq!(items_of_the_example("project.pleand").len(), 2);
}
