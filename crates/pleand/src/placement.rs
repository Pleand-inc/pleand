use std::fmt;
use std::path::Path;

use pleand_syntax::{File, Item, Keyword, Span};

use crate::project::{MAIN_FILE, PROJECT_FILE};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    MainFile,
    ProjectFile,
    Module,
}

impl Place {
    pub fn of(relative: &Path) -> Self {
        if relative == Path::new(MAIN_FILE) {
            Self::MainFile
        } else if relative == Path::new(PROJECT_FILE) {
            Self::ProjectFile
        } else {
            Self::Module
        }
    }
}

pub enum Misplaced {
    Manage,
    Environment,
    NotAnEnvironment,
}

impl fmt::Display for Misplaced {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manage => write!(
                formatter,
                "a `manage` block stands in `{MAIN_FILE}` at the top of the project"
            ),
            Self::Environment => write!(
                formatter,
                "an `environment` block stands in `{PROJECT_FILE}` at the top of the project"
            ),
            Self::NotAnEnvironment => {
                write!(
                    formatter,
                    "`{PROJECT_FILE}` holds `environment` blocks alone"
                )
            }
        }
    }
}

fn keyword_of(item: &Item) -> Keyword {
    match item {
        Item::Use(_) => Keyword::Use,
        Item::Let(_) => Keyword::Let,
        Item::Function(_) => Keyword::Fn,
        Item::Struct(_) => Keyword::Struct,
        Item::Enum(_) => Keyword::Enum,
        Item::Manage(_) => Keyword::Manage,
        Item::Environment(_) => Keyword::Environment,
    }
}

fn misplaced(keyword: Keyword, place: Place) -> Option<Misplaced> {
    if place == Place::ProjectFile {
        (keyword != Keyword::Environment).then_some(Misplaced::NotAnEnvironment)
    } else if keyword == Keyword::Environment {
        Some(Misplaced::Environment)
    } else if keyword == Keyword::Manage && place == Place::Module {
        Some(Misplaced::Manage)
    } else {
        None
    }
}

fn first_word(item: &Item, keyword: Keyword) -> Span {
    let start = item.span().start;
    Span {
        start,
        end: start + keyword.to_string().len(),
    }
}

pub fn first_misplaced(file: &File, place: Place) -> Option<(Misplaced, Span)> {
    file.items.iter().find_map(|item| {
        let keyword = keyword_of(item);
        misplaced(keyword, place).map(|found| (found, first_word(item, keyword)))
    })
}
