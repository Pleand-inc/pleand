use std::fmt;

use js_sys::Error;
use pleand_project::NotOfItsForm;
use wasm_bindgen::JsValue;

const MOST_CHARACTERS_BEFORE_THE_PLACE: usize = 60;

pub enum Mistake {
    NoPlainObject(String),
    HiddenKey(String),
    NoText(String),
    HalfACharacter(String),
    OfNoUse {
        what: String,
        kind: String,
    },
    NotRead {
        what: String,
        json: String,
        failure: serde_json::Error,
    },
    NotOfItsForm(NotOfItsForm),
    NotWritten(serde_json::Error),
    Thrown(JsValue),
}

fn end_of(json: &str, column: usize) -> String {
    let read = String::from_utf8_lossy(json.as_bytes().get(..column).unwrap_or(json.as_bytes()));
    let left_out = read
        .chars()
        .count()
        .saturating_sub(MOST_CHARACTERS_BEFORE_THE_PLACE);
    read.chars().skip(left_out).collect()
}

fn without_its_place(failure: &serde_json::Error) -> String {
    let told = failure.to_string();
    let place = format!(" at line {} column {}", failure.line(), failure.column());
    told.strip_suffix(&place).unwrap_or(&told).to_owned()
}

impl fmt::Display for Mistake {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPlainObject(what) => write!(formatter, "{what} is no plain object"),
            Self::HiddenKey(what) => write!(
                formatter,
                "{what} has a key that is a symbol or that `Object.keys` leaves out"
            ),
            Self::NoText(what) => write!(formatter, "{what} is no text"),
            Self::HalfACharacter(what) => write!(
                formatter,
                "{what} holds one half of a character of two units"
            ),
            Self::OfNoUse { what, kind } => write!(formatter, "{what} cannot be `{kind}`"),
            Self::NotRead {
                what,
                json,
                failure,
            } => write!(
                formatter,
                "{what} is not of its form: {}, where its JSON has `{}`",
                without_its_place(failure),
                end_of(json, failure.column())
            ),
            Self::NotOfItsForm(written) => write!(formatter, "{written}"),
            Self::NotWritten(failure) => {
                write!(formatter, "the answer cannot be written as JSON: {failure}")
            }
            Self::Thrown(_) => formatter.write_str("the program threw while its argument was read"),
        }
    }
}

impl From<Mistake> for JsValue {
    fn from(mistake: Mistake) -> Self {
        match mistake {
            Mistake::Thrown(thrown) => thrown,
            told @ (Mistake::NoPlainObject(_)
            | Mistake::HiddenKey(_)
            | Mistake::NoText(_)
            | Mistake::HalfACharacter(_)
            | Mistake::OfNoUse { .. }
            | Mistake::NotRead { .. }
            | Mistake::NotOfItsForm(_)
            | Mistake::NotWritten(_)) => Error::new(&told.to_string()).into(),
        }
    }
}
