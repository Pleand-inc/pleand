use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::de::IgnoredAny;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Number {
    #[serde(rename = "#bigint")]
    written: String,
}

#[derive(Debug, Deserialize)]
pub struct Entries<T> {
    #[serde(rename = "#map")]
    entries: Vec<(String, T)>,
}

#[derive(Debug, Deserialize)]
pub struct Set<T> {
    #[serde(rename = "#set")]
    members: Vec<T>,
}

#[derive(Debug, Deserialize)]
pub struct Pair {
    #[serde(rename = "#tup")]
    parts: (String, Number),
}

#[derive(Debug, Deserialize)]
pub struct Names {
    #[serde(rename = "#set")]
    pub names: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "tag", content = "value")]
pub enum Kind {
    Making(IgnoredAny),
    Change(IgnoredAny),
    Deletion(IgnoredAny),
}

#[derive(Debug, Deserialize)]
pub struct Request {
    pub thing: String,
    pub kind: Kind,
    there: Number,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "tag", content = "value")]
pub enum Note {
    NoRequest(IgnoredAny),
    Requested(Request),
}

#[derive(Debug, Deserialize)]
pub struct Held {
    copies: Number,
    value: Number,
}

#[derive(Debug, Deserialize)]
pub struct Run {
    number: Number,
}

#[derive(Debug, Deserialize)]
pub struct Records {
    number: Number,
    #[serde(rename = "hasEnded")]
    pub has_ended: bool,
    last: Number,
    ahead: Entries<Number>,
    made: Names,
    pub request: Note,
    kept: Set<Pair>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "tag", content = "value")]
enum Pick {
    Some(String),
    None(IgnoredAny),
}

#[derive(Debug, Deserialize)]
struct Picks {
    who: Pick,
}

#[derive(Debug, Deserialize)]
pub struct State {
    #[serde(rename = "carryingOut::migrations")]
    migrations: Vec<Entries<Number>>,
    #[serde(rename = "carryingOut::records")]
    pub records: Records,
    #[serde(rename = "carryingOut::runs")]
    runs: Entries<Run>,
    #[serde(rename = "carryingOut::service")]
    service: Entries<Held>,
    #[serde(rename = "mbt::actionTaken")]
    pub act: String,
    #[serde(rename = "mbt::nondetPicks")]
    picks: Picks,
}

#[derive(Debug, Deserialize)]
pub struct Trace {
    pub states: Vec<State>,
}

pub type Values = BTreeMap<String, i64>;

impl Number {
    fn value(&self) -> i64 {
        self.written.parse().unwrap()
    }
}

impl<T> Entries<T> {
    fn get(&self, name: &str) -> &T {
        let mut entries = self.entries.iter();
        &entries.find(|(entry, _)| entry == name).unwrap().1
    }
}

impl Request {
    pub fn there(&self) -> Option<i64> {
        Some(self.there.value()).filter(|value| *value >= 0)
    }
}

impl Trace {
    pub fn read(file: &Path, module: &str) -> Self {
        let written = fs::read_to_string(file).unwrap();
        let of_the_module = format!("\"{module}::carryingOut::");
        serde_json::from_str(&written.replace(&of_the_module, "\"carryingOut::")).unwrap()
    }
}

impl State {
    pub fn who(&self) -> Option<&str> {
        match &self.picks.who {
            Pick::Some(who) => Some(who),
            Pick::None(_) => None,
        }
    }

    pub fn number_of_the_last_run(&self) -> i64 {
        self.records.number.value()
    }

    pub fn count_of_the_made(&self) -> usize {
        self.records.made.names.len()
    }

    pub fn kept(&self) -> impl Iterator<Item = (&str, i64)> {
        let kept = self.records.kept.members.iter();
        kept.map(|pair| (pair.parts.0.as_str(), pair.parts.1.value()))
    }

    pub fn is_replaced(&self, who: &str) -> bool {
        self.runs.get(who).number.value() != self.number_of_the_last_run()
    }

    pub fn after_each_migration(&self) -> Vec<Values> {
        let migrations = self.migrations.iter().skip(1);
        migrations
            .map(|state| {
                let things = state.entries.iter();
                things
                    .map(|(thing, value)| (thing.clone(), value.value()))
                    .collect()
            })
            .collect()
    }

    pub fn things_of_the_service(&self) -> BTreeMap<String, (i64, i64)> {
        let things = self.service.entries.iter();
        things
            .map(|(thing, held)| {
                let held = (held.copies.value(), held.value.value());
                (thing.clone(), held)
            })
            .collect()
    }

    fn value_in_the_records(&self, thing: &str) -> i64 {
        if !self.records.made.names.iter().any(|made| made == thing) {
            return 0;
        }
        let moment = match self.records.ahead.get(thing).value() {
            -1 => self.records.last.value(),
            ahead => ahead,
        };
        let moment = usize::try_from(moment).unwrap();
        self.migrations[moment].get(thing).value()
    }

    pub fn things_of_the_records(&self) -> Values {
        let things = self.service.entries.iter();
        things
            .map(|(thing, _)| (thing.clone(), self.value_in_the_records(thing)))
            .filter(|(_, value)| *value > 0)
            .collect()
    }
}
