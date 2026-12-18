use std::fmt;
use std::io;

use pleand_syntax::{Placed, Span};

use crate::placement::Misplaced;

pub enum Fault {
    Text(pleand_syntax::Fault),
    Misplaced { misplaced: Misplaced, span: Span },
    FileNotRead(io::Error),
    FolderNotRead(io::Error),
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(fault) => write!(formatter, "{fault}"),
            Self::Misplaced { misplaced, .. } => write!(formatter, "{misplaced}"),
            Self::FileNotRead(cause) => write!(formatter, "the file could not be read: {cause}"),
            Self::FolderNotRead(cause) => {
                write!(formatter, "the folder could not be read: {cause}")
            }
        }
    }
}

impl Placed for Fault {
    fn span(&self) -> Option<Span> {
        match self {
            Self::Text(fault) => fault.span(),
            Self::Misplaced { span, .. } => Some(*span),
            Self::FileNotRead(_) | Self::FolderNotRead(_) => None,
        }
    }
}
