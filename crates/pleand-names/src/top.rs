use pleand_syntax::{File, Item, Name, Span, Use};

use crate::built_in::BuiltIn;
use crate::checker::{Checker, Top, TopKind, UseOfAFile};
use crate::fault::Problem;
use crate::meaning::Meaning;
use crate::project::Place;

pub(crate) struct Found {
    pub(crate) place: Place,
    pub(crate) module: String,
}

pub(crate) fn joined(names: &[Name]) -> String {
    names
        .iter()
        .map(|name| name.text.as_str())
        .collect::<Vec<_>>()
        .join("::")
}

pub(crate) fn span_of(names: &[Name]) -> Option<Span> {
    Some(Span {
        start: names.first()?.span.start,
        end: names.last()?.span.end,
    })
}

impl Checker {
    pub(crate) fn top_names(&mut self, tree: &File) {
        for item in &tree.items {
            match item {
                Item::Use(used) => self.bring_in(used),
                Item::Let(line) => self.give(&line.name, TopKind::Own),
                Item::Function(function) => self.give(&function.name, TopKind::Own),
                Item::Struct(record) => self.give(&record.name, TopKind::Own),
                Item::Enum(enumeration) => self.give(&enumeration.name, TopKind::Own),
                Item::Manage(_) | Item::Environment(_) => {}
            }
        }
    }

    fn give(&mut self, name: &Name, kind: TopKind) {
        if BuiltIn::named(&name.text).is_some() {
            self.fault(Problem::BuiltInGivenAgain(name.text.clone()), name.span);
        } else if let Some(earlier) = self.top.get(&name.text) {
            let earlier = earlier.span.start;
            self.repeat(name, earlier);
        } else {
            self.top.insert(
                name.text.clone(),
                Top {
                    span: name.span,
                    kind,
                },
            );
        }
    }

    fn bring_in(&mut self, used: &Use) {
        let found = self.module_of_a_use(used);
        for name in &used.names {
            let meaning = found.as_ref().and_then(|found| self.item_of(found, name));
            if let Some(meaning) = &meaning {
                self.mean(name.span, meaning.clone());
            }
            self.give(name, TopKind::Brought(meaning));
        }
    }

    fn module_of_a_use(&mut self, used: &Use) -> Option<Found> {
        let module = joined(&used.module.names);
        let span = used.module.span;
        if self.module.as_deref() == Some(module.as_str()) {
            self.fault(Problem::UseOfItsOwnModule(module), span);
            return None;
        }
        if let Some(place) = self.project.place_of(&module) {
            self.use_place(place, span);
            return Some(Found { place, module });
        }
        let problem = used
            .names
            .iter()
            .map(|name| format!("{module}::{}", name.text))
            .find(|inner| self.project.place_of(inner).is_some())
            .map_or_else(
                || Problem::NoSuchModule(module.clone()),
                |inner| Problem::UseOfAModule {
                    missing: module.clone(),
                    module: inner,
                },
            );
        self.fault(problem, span);
        None
    }

    pub(crate) fn module_of_a_path(&mut self, names: &[Name]) -> Option<Found> {
        let module = joined(names);
        let span = span_of(names)?;
        if self.module.as_deref() == Some(module.as_str()) {
            self.fault(Problem::PathToItsOwnModule(module), span);
            return None;
        }
        let Some(place) = self.project.place_of(&module) else {
            self.fault(Problem::NoSuchModule(module), span);
            return None;
        };
        self.use_place(place, span);
        Some(Found { place, module })
    }

    fn use_place(&mut self, place: Place, span: Span) {
        if let Place::File(to) = place {
            self.uses_of_files.push(UseOfAFile {
                from: self.file,
                to,
                span,
            });
        }
    }

    pub(crate) fn item_of(&mut self, found: &Found, name: &Name) -> Option<Meaning> {
        let meaning = self.project.gives(found.place, &name.text);
        if meaning.is_none() {
            self.fault(
                Problem::NoSuchName {
                    module: found.module.clone(),
                    name: name.text.clone(),
                },
                name.span,
            );
        }
        meaning
    }
}
