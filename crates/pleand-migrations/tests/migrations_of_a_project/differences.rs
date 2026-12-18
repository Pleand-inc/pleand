#![cfg(test)]

use pleand_migrations::{Answers, Difference, Open};

use crate::helpers::{agreed, providers, rename, things};

pub fn difference(before: &[&str], after: &[&str]) -> Difference {
    Difference::between(things(before), things(after), &providers()).unwrap()
}

pub fn renamed(pairs: &[(&str, &str)]) -> Answers {
    Answers {
        renames: pairs.iter().map(|(from, to)| rename(from, to)).collect(),
        ..Answers::default()
    }
}

pub fn none_renamed() -> Answers {
    Answers {
        no_other_rename: true,
        ..agreed()
    }
}

pub fn operations(difference: &Difference, answers: &Answers) -> Vec<String> {
    match difference.operations(answers) {
        Ok(operations) => operations.iter().map(ToString::to_string).collect(),
        Err(open) => panic!("{answers:?} left {open:?}"),
    }
}

pub fn open(difference: &Difference, answers: &Answers) -> Open {
    match difference.operations(answers) {
        Ok(operations) => panic!("{answers:?} gave {operations:?}"),
        Err(open) => open,
    }
}
