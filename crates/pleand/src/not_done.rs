use std::fmt;
use std::io;

pub enum NotDone {
    FileNotRead(io::Error),
    FolderNotRead(io::Error),
    FileNotWritten(io::Error),
    FolderNotMade(io::Error),
}

impl fmt::Display for NotDone {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileNotRead(cause) => write!(formatter, "the file could not be read: {cause}"),
            Self::FolderNotRead(cause) => {
                write!(formatter, "the folder could not be read: {cause}")
            }
            Self::FileNotWritten(cause) => {
                write!(formatter, "the file could not be written: {cause}")
            }
            Self::FolderNotMade(cause) => {
                write!(formatter, "the folder could not be made: {cause}")
            }
        }
    }
}
