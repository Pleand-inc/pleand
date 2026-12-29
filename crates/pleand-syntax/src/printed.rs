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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineAndColumn {
    pub line: usize,
    pub column: usize,
}

fn text_before_on_its_line(bytes: &[u8], offset: usize) -> String {
    text_between(bytes, line_start(bytes, offset), offset)
}

#[must_use]
pub fn line_and_column_of(fault: &impl Placed, bytes: &[u8]) -> Option<LineAndColumn> {
    let offset = fault.span()?.start;
    Some(LineAndColumn {
        line: line_number(bytes, offset),
        column: text_before_on_its_line(bytes, offset).chars().count() + 1,
    })
}

#[must_use]
pub fn printed(fault: &impl Placed, file: &str, bytes: &[u8]) -> String {
    let (Some(span), Some(place)) = (fault.span(), line_and_column_of(fault, bytes)) else {
        return format!("error: {fault}\n --> {file}\n");
    };
    let start = line_start(bytes, span.start);
    let end = line_end(bytes, span.start);
    let line = text_between(bytes, start, end);
    let lead = text_before_on_its_line(bytes, span.start);
    let part = text_between(bytes, span.start, span.end.min(end));
    let part = part.strip_suffix('\r').unwrap_or(&part);
    let marks: String = lead
        .chars()
        .map(|character| if character == '\t' { '\t' } else { ' ' })
        .chain(iter::repeat_n('^', part.chars().count().max(1)))
        .collect();
    format!(
        "error: {fault}\n --> {file}:{}:{}\n{}\n{marks}\n",
        place.line,
        place.column,
        line.strip_suffix('\r').unwrap_or(&line),
    )
}
