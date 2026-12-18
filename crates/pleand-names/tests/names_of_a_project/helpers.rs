#![cfg(test)]

use pleand_names::{names_of, Fault, Meaning, Names, ProjectFile, Provider};
use pleand_syntax::{read, Span};

pub fn cafe24() -> Provider {
    Provider {
        name: "cafe24".to_owned(),
        types: ["Shop", "Category", "Product"].map(str::to_owned).to_vec(),
    }
}

pub fn result_of(files: &[(&str, &str)]) -> Result<Names, Vec<Fault>> {
    let files: Vec<ProjectFile> = files
        .iter()
        .map(|(path, text)| ProjectFile {
            path: (*path).to_owned(),
            tree: read(text.as_bytes())
                .unwrap_or_else(|fault| panic!("{path} gave the fault of its text {fault}")),
        })
        .collect();
    names_of(&files, &[cafe24()])
}

pub fn names(files: &[(&str, &str)]) -> Names {
    result_of(files).unwrap_or_else(|faults| panic!("{files:?} gave the faults {faults:?}"))
}

pub fn assert_no_fault(files: &[(&str, &str)]) {
    names(files);
}

pub fn faults(files: &[(&str, &str)]) -> Vec<Fault> {
    match result_of(files) {
        Ok(names) => panic!("{files:?} gave no fault: {names:?}"),
        Err(faults) => faults,
    }
}

fn is_part_of_a_name(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

pub fn words(text: &str, word: &str) -> Vec<Span> {
    text.match_indices(word)
        .map(|(start, _)| Span {
            start,
            end: start + word.len(),
        })
        .filter(|span| {
            let before = text
                .get(..span.start)
                .and_then(|before| before.chars().next_back());
            let after = text.get(span.end..).and_then(|after| after.chars().next());
            !before.is_some_and(is_part_of_a_name) && !after.is_some_and(is_part_of_a_name)
        })
        .collect()
}

pub fn nth(text: &str, word: &str, count: usize) -> Span {
    *words(text, word)
        .get(count - 1)
        .unwrap_or_else(|| panic!("{text:?} holds no {count}th {word:?}"))
}

pub fn first(text: &str, word: &str) -> Span {
    nth(text, word, 1)
}

pub fn last(text: &str, word: &str) -> Span {
    *words(text, word)
        .last()
        .unwrap_or_else(|| panic!("{text:?} holds no {word:?}"))
}

pub fn after(text: &str, anchor: &str, word: &str) -> Span {
    let from = text
        .find(anchor)
        .unwrap_or_else(|| panic!("{text:?} holds no {anchor:?}"));
    *words(text, word)
        .iter()
        .find(|span| span.start >= from)
        .unwrap_or_else(|| panic!("{text:?} holds no {word:?} after {anchor:?}"))
}

pub fn part(text: &str, part: &str) -> Span {
    let start = text
        .find(part)
        .unwrap_or_else(|| panic!("{text:?} holds no {part:?}"));
    Span {
        start,
        end: start + part.len(),
    }
}

pub fn assert_faults(files: &[(&str, &str)], expected: &[(&str, Option<Span>, &str)]) {
    let found = faults(files);
    assert_eq!(
        found.len(),
        expected.len(),
        "{files:?} gave {found:?} in place of {expected:?}"
    );
    for (fault, (file, span, words)) in found.iter().zip(expected) {
        assert_eq!(fault.file, *file, "{files:?} gave {fault:?}");
        assert_eq!(fault.span, *span, "{files:?} gave {fault:?}");
        assert!(
            fault.to_string().contains(words),
            "{files:?} gave {fault:?}, whose message {:?} does not say {words:?}",
            fault.to_string()
        );
    }
}

pub fn assert_meaning(names: &Names, at: (&str, Span), meaning: &Meaning) {
    let (file, span) = at;
    assert_eq!(
        names.meaning(file, span.start),
        Some(meaning),
        "{file} at {span:?}"
    );
}

pub fn item(file: &str, name: &str) -> Meaning {
    Meaning::Item {
        file: file.to_owned(),
        name: name.to_owned(),
    }
}

pub fn variant(file: &str, enumeration: &str, name: &str) -> Meaning {
    Meaning::Variant {
        file: file.to_owned(),
        enumeration: enumeration.to_owned(),
        name: name.to_owned(),
    }
}

pub fn of_cafe24(name: &str) -> Meaning {
    Meaning::TypeOfAProvider {
        provider: "cafe24".to_owned(),
        name: name.to_owned(),
    }
}
