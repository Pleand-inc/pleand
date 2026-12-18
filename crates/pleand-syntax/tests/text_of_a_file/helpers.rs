#![cfg(test)]

use pleand_syntax::{read, Expr, Fault, File, Item, Span};

use crate::shapes;

pub fn tree_of(text: &str) -> File {
    match read(text.as_bytes()) {
        Ok(file) => file,
        Err(fault) => panic!("{text:?} gave the fault {fault} at {:?}", fault.span()),
    }
}

pub fn fault_of(text: &str) -> Fault {
    match read(text.as_bytes()) {
        Ok(file) => panic!("{text:?} gave a tree: {file:?}"),
        Err(fault) => fault,
    }
}

pub fn items_of(text: &str) -> Vec<String> {
    tree_of(text).items.iter().map(shapes::item).collect()
}

pub fn value_tree(text: &str, name: &str) -> Expr {
    tree_of(text)
        .items
        .into_iter()
        .find_map(|item| {
            if let Item::Let(line) = item {
                (line.name.text == name).then_some(line.value)
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("{text:?} names no value {name}"))
}

pub fn value_of(text: &str, name: &str) -> String {
    shapes::expr(&value_tree(text, name))
}

pub fn span(start: usize, end: usize) -> Span {
    Span { start, end }
}

pub fn first(text: &str, part: &str) -> Span {
    let start = text
        .find(part)
        .unwrap_or_else(|| panic!("{text:?} holds no {part:?}"));
    span(start, start + part.len())
}

pub fn last(text: &str, part: &str) -> Span {
    let start = text
        .rfind(part)
        .unwrap_or_else(|| panic!("{text:?} holds no {part:?}"));
    span(start, start + part.len())
}

pub fn end_of(text: &str) -> Span {
    span(text.len(), text.len())
}

pub fn assert_fault(text: &str, at: Span, says: &str) {
    let fault = fault_of(text);
    assert_eq!(fault.span(), Some(at), "{text:?} gave {fault}");
    assert!(
        fault.to_string().contains(says),
        "{text:?} gave {fault:?}, which does not say {says:?}"
    );
}

pub fn assert_fault_at(text: &str, at: Span) {
    assert_fault(text, at, "");
}
