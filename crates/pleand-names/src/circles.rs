use std::collections::HashMap;

use pleand_syntax::{File, Item, Span};

use crate::checker::Checker;
use crate::fault::{Fault, Problem};
use crate::graph::groups_with_those_they_use_first;

fn first_place(edges: &[(usize, usize, Span)], from: usize, group: &[usize]) -> Option<Span> {
    edges
        .iter()
        .filter(|(one, other, _)| *one == from && group.contains(other))
        .map(|(_, _, span)| *span)
        .min_by_key(|span| span.start)
}

fn top_values(tree: &File) -> Vec<(String, bool)> {
    let mut values: Vec<(String, bool)> = Vec::new();
    for item in &tree.items {
        let (name, is_let) = match item {
            Item::Let(line) => (&line.name.text, true),
            Item::Function(function) => (&function.name.text, false),
            Item::Use(_)
            | Item::Struct(_)
            | Item::Enum(_)
            | Item::Manage(_)
            | Item::Environment(_) => continue,
        };
        if values.iter().all(|(other, _)| other != name) {
            values.push((name.clone(), is_let));
        }
    }
    values
}

impl Checker {
    pub(crate) fn circles_of_names(&mut self, tree: &File) {
        let values = top_values(tree);
        let index: HashMap<&str, usize> = values
            .iter()
            .enumerate()
            .map(|(position, (name, _))| (name.as_str(), position))
            .collect();
        let edges: Vec<(usize, usize, Span)> = self
            .uses_of_names
            .iter()
            .filter_map(|used| {
                Some((
                    *index.get(used.from.as_str())?,
                    *index.get(used.to.as_str())?,
                    used.span,
                ))
            })
            .collect();
        let pairs: Vec<(usize, usize)> = edges.iter().map(|(from, to, _)| (*from, *to)).collect();
        for group in groups_with_those_they_use_first(values.len(), &pairs) {
            let names: Vec<String> = group
                .iter()
                .filter_map(|member| values.get(*member).map(|(name, _)| name.clone()))
                .collect();
            let Some(first) = group.first().copied() else {
                continue;
            };
            let Some(span) = first_place(&edges, first, &group) else {
                continue;
            };
            let problem = match names.as_slice() {
                [name] if values.get(first).is_some_and(|(_, is_let)| *is_let) => {
                    Problem::NameUsesItself(name.clone())
                }
                [_] => continue,
                [..] => Problem::NamesInACircle(names),
            };
            self.fault(problem, span);
        }
    }

    pub(crate) fn circles_of_files(&mut self) {
        let edges: Vec<(usize, usize, Span)> = self
            .uses_of_files
            .iter()
            .map(|used| (used.from, used.to, used.span))
            .collect();
        let pairs: Vec<(usize, usize)> = edges.iter().map(|(from, to, _)| (*from, *to)).collect();
        for group in groups_with_those_they_use_first(self.project.files.len(), &pairs) {
            let [first, _, ..] = group.as_slice() else {
                continue;
            };
            let Some(span) = first_place(&edges, *first, &group) else {
                continue;
            };
            let Some(file) = self.project.files.get(*first).map(|file| file.path.clone()) else {
                continue;
            };
            let modules = group
                .iter()
                .filter_map(|member| self.project.files.get(*member)?.module.clone())
                .collect();
            self.fault_of_a_file(Fault {
                file,
                problem: Problem::FilesInACircle(modules),
                span: Some(span),
            });
        }
    }
}
