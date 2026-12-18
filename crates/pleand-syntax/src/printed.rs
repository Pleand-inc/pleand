use std::fmt;
use std::iter;

use crate::fault::Fault;
use crate::tree::Span;

fn before(bytes: &[u8], offset: usize) -> &[u8] {
    bytes.get(..offset).unwrap_or(bytes)
}

fn line_number(bytes: &[u8], offset: usize) -> usize {
    before(bytes, offset).split(|byte| *byte == b'\n').count()
}

fn line_start(bytes: &[u8], offset: usize) -> usize {
    before(bytes, offset)
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |end_of_line| end_of_line + 1)
}

fn line_end(bytes: &[u8], offset: usize) -> usize {
    let rest = bytes.get(offset..).unwrap_or_default();
    offset
        + rest
            .iter()
            .position(|byte| *byte == b'\n')
            .unwrap_or(rest.len())
}

fn text_between(bytes: &[u8], start: usize, end: usize) -> String {
    String::from_utf8_lossy(bytes.get(start..end).unwrap_or_default()).into_owned()
}

pub trait Placed: fmt::Display {
    fn span(&self) -> Option<Span>;
}

impl Placed for Fault {
    fn span(&self) -> Option<Span> {
        Fault::span(self)
    }
}

#[must_use]
pub fn printed(fault: &impl Placed, file: &str, bytes: &[u8]) -> String {
    let Some(span) = fault.span() else {
        return format!("error: {fault}\n --> {file}\n");
    };
    let start = line_start(bytes, span.start);
    let end = line_end(bytes, span.start);
    let line = text_between(bytes, start, end);
    let lead = text_between(bytes, start, span.start);
    let part = text_between(bytes, span.start, span.end.min(end));
    let part = part.strip_suffix('\r').unwrap_or(&part);
    let marks: String = lead
        .chars()
        .map(|character| if character == '\t' { '\t' } else { ' ' })
        .chain(iter::repeat_n('^', part.chars().count().max(1)))
        .collect();
    format!(
        "error: {fault}\n --> {file}:{}:{}\n{}\n{marks}\n",
        line_number(bytes, span.start),
        lead.chars().count() + 1,
        line.strip_suffix('\r').unwrap_or(&line),
    )
}
