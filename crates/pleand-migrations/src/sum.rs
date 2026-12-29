use sha2::{Digest, Sha256};

use crate::snapshot::SNAPSHOT;

pub const SUM: &str = "sum";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Line {
    pub(crate) name: String,
    pub(crate) hash: String,
}

pub(crate) struct Sum {
    pub(crate) text: String,
    pub(crate) migrations: Vec<Line>,
    pub(crate) snapshot: Line,
}

fn lines_without_carriage_returns(bytes: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = bytes.split(|byte| *byte == b'\n').collect();
    let after_the_last_end = lines.pop();
    for line in &mut lines {
        *line = line.strip_suffix(b"\r").unwrap_or(line);
    }
    lines.extend(after_the_last_end);
    lines
}

impl Line {
    pub(crate) fn after(last: Option<&Self>, name: &str, bytes: &[u8]) -> Self {
        let before = last.map_or("", |line| &line.hash);
        let mut hash = Sha256::new();
        hash.update(format!("{before}\n{name}\n"));
        hash.update(lines_without_carriage_returns(bytes).join(&b'\n'));
        let digits: Vec<String> = hash
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Self {
            name: name.to_owned(),
            hash: digits.concat(),
        }
    }

    fn of(written: &str) -> Option<Self> {
        let (name, hash) = written.split_once(' ')?;
        Some(Self {
            name: name.to_owned(),
            hash: hash.to_owned(),
        })
    }
}

impl Sum {
    pub(crate) fn read(bytes: &[u8]) -> Option<Self> {
        let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
        let mut migrations: Vec<Line> = text.lines().map(Line::of).collect::<Option<_>>()?;
        let snapshot = migrations.pop().filter(|line| line.name == SNAPSHOT)?;
        Some(Self {
            text,
            migrations,
            snapshot,
        })
    }
}

pub(crate) fn written_sum(migrations: &[Line], snapshot: &Line) -> String {
    let lines: Vec<String> = migrations
        .iter()
        .chain([snapshot])
        .map(|line| format!("{} {}\n", line.name, line.hash))
        .collect();
    lines.concat()
}
