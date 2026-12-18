#![cfg(test)]

use pleand_names::{names_of, ProjectFile};
use pleand_recursion::{faults_of, Fault};
use pleand_syntax::{read, Placed, Span};

pub const BRANCH: &str = "struct Branch { name: Text, children: List<Branch> }\n";

pub const CUT: &str = "fn cut(a: List<Int>) -> List<Int> { a }\n";

fn faults(text: &str) -> Vec<Fault> {
    let files = [ProjectFile {
        path: "main.pleand".to_owned(),
        tree: read(text.as_bytes())
            .unwrap_or_else(|fault| panic!("{text:?} has a fault of its text: {fault}")),
    }];
    let names = names_of(&files, &[])
        .unwrap_or_else(|faults| panic!("{text:?} has faults of its names: {faults:?}"));
    faults_of(&files, names)
}

pub fn following(text: &str, lead: &str, part: &str) -> Span {
    let whole = format!("{lead}{part}");
    let found: Vec<usize> = text
        .match_indices(&whole)
        .map(|(start, _)| start + lead.len())
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{text:?} is to hold {whole:?} once, so that the place of {part:?} is sure"
    );
    Span {
        start: found[0],
        end: found[0] + part.len(),
    }
}

pub fn only(text: &str, part: &str) -> Span {
    following(text, "", part)
}

pub fn assert_no_fault(text: &str) {
    let found = faults(text);
    assert!(
        found.is_empty(),
        "{text:?} gave {found:?} in place of no fault"
    );
}

pub fn assert_faults(text: &str, places: &[Span], says: &[&str]) {
    let found = faults(text);
    assert_eq!(
        found
            .iter()
            .map(|fault| (fault.file.as_str(), Placed::span(fault)))
            .collect::<Vec<_>>(),
        places
            .iter()
            .map(|span| ("main.pleand", Some(*span)))
            .collect::<Vec<_>>(),
        "{text:?} gave {found:?}"
    );
    for fault in &found {
        let message = fault.to_string();
        for words in says {
            assert!(
                message.contains(words),
                "{text:?} gave the message {message:?}, which does not say {words:?}"
            );
        }
    }
}
