use std::collections::HashMap;

use pleand_syntax::{File, Item, Span};

use crate::checker::Checker;
use crate::fault::{Fault, Problem};

struct Search {
    next: Vec<Vec<usize>>,
    order: Vec<Option<usize>>,
    low: Vec<usize>,
    held: Vec<bool>,
    stack: Vec<usize>,
    visited: usize,
    groups: Vec<Vec<usize>>,
}

impl Search {
    fn order_of(&self, node: usize) -> Option<usize> {
        self.order.get(node).copied().flatten()
    }

    fn low_of(&self, node: usize) -> usize {
        self.low.get(node).copied().unwrap_or_default()
    }

    fn visit(&mut self, node: usize) {
        if let Some(order) = self.order.get_mut(node) {
            *order = Some(self.visited);
        }
        if let Some(low) = self.low.get_mut(node) {
            *low = self.visited;
        }
        if let Some(held) = self.held.get_mut(node) {
            *held = true;
        }
        self.visited += 1;
        self.stack.push(node);
    }

    fn lower(&mut self, node: usize, value: usize) {
        if let Some(low) = self.low.get_mut(node) {
            *low = (*low).min(value);
        }
    }

    fn close(&mut self, node: usize) {
        let mut group = Vec::new();
        while let Some(member) = self.stack.pop() {
            if let Some(held) = self.held.get_mut(member) {
                *held = false;
            }
            group.push(member);
            if member == node {
                break;
            }
        }
        group.sort_unstable();
        self.groups.push(group);
    }

    fn from(&mut self, root: usize) {
        self.visit(root);
        let mut path = vec![(root, 0)];
        while let Some((node, edge)) = path.pop() {
            let target = self.next.get(node).and_then(|next| next.get(edge)).copied();
            if let Some(target) = target {
                path.push((node, edge + 1));
                match self.order_of(target) {
                    None => {
                        self.visit(target);
                        path.push((target, 0));
                    }
                    Some(order) => {
                        if self.held.get(target).copied().unwrap_or_default() {
                            self.lower(node, order);
                        }
                    }
                }
                continue;
            }
            if let Some((parent, _)) = path.last() {
                let parent = *parent;
                self.lower(parent, self.low_of(node));
            }
            if Some(self.low_of(node)) == self.order_of(node) {
                self.close(node);
            }
        }
    }
}

fn groups(count: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut next = vec![Vec::new(); count];
    for (from, to) in edges {
        if let Some(targets) = next.get_mut(*from) {
            targets.push(*to);
        }
    }
    let mut search = Search {
        next,
        order: vec![None; count],
        low: vec![0; count],
        held: vec![false; count],
        stack: Vec::new(),
        visited: 0,
        groups: Vec::new(),
    };
    for root in 0..count {
        if search.order_of(root).is_none() {
            search.from(root);
        }
    }
    search.groups
}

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
        for group in groups(values.len(), &pairs) {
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
        for group in groups(self.project.files.len(), &pairs) {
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
