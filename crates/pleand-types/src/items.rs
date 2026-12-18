use std::collections::HashMap;

use pleand_names::{groups_with_those_they_use_first, Meaning, ProjectFile};
use pleand_syntax::{EntryKind, Environment, Expr, Function, Item, Let, Manage, Name, NamedValue};

use crate::checker::{Checker, Typed};
use crate::requirements::Requirement;
use crate::types::{Shape, Ty, ON_DRIFT, RECORDS};

impl Checker {
    pub(crate) fn items(&mut self, files: &[&ProjectFile]) {
        for (file, item) in self.lines_after_those_they_use(files) {
            let Some(file) = files.get(file) else {
                continue;
            };
            if let Some(Item::Let(line)) = file.tree.items.get(item) {
                self.file.clone_from(&file.path);
                self.line(line);
            }
        }
        for file in files {
            self.file.clone_from(&file.path);
            for item in &file.tree.items {
                match item {
                    Item::Function(function) => self.function(function),
                    Item::Manage(manage) => self.manage(manage),
                    Item::Environment(environment) => self.environment(environment),
                    Item::Use(_) | Item::Let(_) | Item::Struct(_) | Item::Enum(_) => {}
                }
            }
        }
    }

    fn lines_after_those_they_use(&self, files: &[&ProjectFile]) -> Vec<(usize, usize)> {
        let mut lines: Vec<(usize, usize)> = Vec::new();
        let mut places: HashMap<(&str, &str), usize> = HashMap::new();
        for (file, project_file) in files.iter().enumerate() {
            for (item, found) in project_file.tree.items.iter().enumerate() {
                if let Item::Let(line) = found {
                    places.insert((&project_file.path, &line.name.text), lines.len());
                    lines.push((file, item));
                }
            }
        }
        let mut edges = Vec::new();
        for (place, (file, item)) in lines.iter().enumerate() {
            let Some(file) = files.get(*file) else {
                continue;
            };
            let Some(Item::Let(line)) = file.tree.items.get(*item) else {
                continue;
            };
            let names = self.names.files.get(&file.path);
            let inside = line.span.start..line.span.end;
            for (_, meaning) in names
                .into_iter()
                .flat_map(|names| names.range(inside.clone()))
            {
                if let Meaning::Item { file, name } = meaning {
                    if let Some(used) = places.get(&(file.as_str(), name.as_str())) {
                        edges.push((place, *used));
                    }
                }
            }
        }
        groups_with_those_they_use_first(lines.len(), &edges)
            .into_iter()
            .flatten()
            .filter_map(|place| lines.get(place).copied())
            .collect()
    }

    fn line(&mut self, line: &Let) {
        let written = line
            .ty
            .as_ref()
            .and_then(|_| self.value(&self.file, &line.name.text));
        let found = self.expression(&line.value, written);
        self.end_of_an_item();
        if written.is_none() {
            let found = self.types.resolved(found);
            self.give(&line.name.text, found);
        }
        self.types.bindings.clear();
    }

    fn function(&mut self, function: &Function) {
        let ty = self.value(&self.file, &function.name.text);
        let Some(Shape::Function { parameters, result }) =
            ty.map(|ty| self.types.shape(ty).clone())
        else {
            return;
        };
        for (parameter, ty) in function.parameters.iter().zip(parameters) {
            self.locals.insert(parameter.name.span.start, ty);
        }
        self.block(&function.body, Some(result));
        self.end_of_an_item();
        self.types.bindings.clear();
    }

    fn manage(&mut self, manage: &Manage) {
        for entry in &manage.entries {
            match &entry.kind {
                EntryKind::Alone(name) => {
                    let value = self.value_of_a_name(name);
                    self.require(value, Requirement::Thing);
                }
                EntryKind::Named(named) => self.entry(&named.value, Requirement::Thing),
                EntryKind::Spread(value) => self.entry(value, Requirement::ListOfThings),
            }
        }
        self.end_of_an_item();
        self.types.bindings.clear();
    }

    fn value_of_a_name(&mut self, name: &Name) -> Typed {
        let meaning = self.meaning(name.span.start);
        Typed {
            span: name.span,
            ty: meaning.map_or(crate::types::UNKNOWN, |meaning| self.value_of(&meaning)),
        }
    }

    fn entry(&mut self, value: &Expr, requirement: Requirement) {
        let ty = self.expression(value, None);
        let value = Typed {
            span: value.span,
            ty,
        };
        self.require(value, requirement);
    }

    fn environment(&mut self, environment: &Environment) {
        for NamedValue { name, value, .. } in &environment.entries {
            let taken: Option<Ty> = match name.text.as_str() {
                "records" => Some(RECORDS),
                "on_drift" => Some(ON_DRIFT),
                _ => None,
            };
            if taken.is_some() {
                self.expression(value, taken);
            } else {
                self.entry(value, Requirement::Target);
            }
        }
        self.end_of_an_item();
        self.types.bindings.clear();
    }
}
