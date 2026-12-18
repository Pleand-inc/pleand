use std::collections::{HashMap, HashSet};

use crate::checker::Checker;
use crate::types::{Shape, Ty};

const LEVELS_THAT_ARE_WRITTEN: usize = 4;
const PARTS_THAT_ARE_WRITTEN: usize = 8;
const LEFT_OUT: &str = "…";

enum Shown {
    Word(&'static str),
    Declared(usize),
    Of(&'static str, Box<Shown>),
    Tuple(Vec<Shown>),
    Function(Vec<Shown>, Box<Shown>),
}

fn declared_in(shown: &Shown, found: &mut HashSet<usize>) {
    match shown {
        Shown::Word(_) => {}
        Shown::Declared(place) => {
            found.insert(*place);
        }
        Shown::Of(_, part) => declared_in(part, found),
        Shown::Tuple(parts) => {
            for part in parts {
                declared_in(part, found);
            }
        }
        Shown::Function(parameters, result) => {
            for part in parameters {
                declared_in(part, found);
            }
            declared_in(result, found);
        }
    }
}

fn text_of(shown: &Shown, names: &HashMap<usize, String>) -> String {
    let all = |parts: &[Shown]| {
        let texts: Vec<String> = parts.iter().map(|part| text_of(part, names)).collect();
        texts.join(", ")
    };
    match shown {
        Shown::Word(word) => (*word).to_owned(),
        Shown::Declared(place) => names.get(place).cloned().unwrap_or_default(),
        Shown::Of(name, part) => format!("{name}<{}>", text_of(part, names)),
        Shown::Tuple(parts) => format!("({})", all(parts)),
        Shown::Function(parameters, result) => {
            format!("fn({}) -> {}", all(parameters), text_of(result, names))
        }
    }
}

impl Checker {
    fn shown(&self, ty: Ty, levels: usize) -> Shown {
        if levels == 0 {
            return Shown::Word(LEFT_OUT);
        }
        let part = |ty: Ty| Box::new(self.shown(ty, levels - 1));
        match self.types.shape(ty) {
            Shape::Unknown | Shape::Open(_) => Shown::Word("_"),
            Shape::Text => Shown::Word("Text"),
            Shape::Int => Shown::Word("Int"),
            Shape::Decimal => Shown::Word("Decimal"),
            Shape::Bool => Shown::Word("Bool"),
            Shape::Secret => Shown::Word("Secret"),
            Shape::Records => Shown::Word("Records"),
            Shape::OnDrift => Shown::Word("OnDrift"),
            Shape::List(ty) => Shown::Of("List", part(*ty)),
            Shape::Option(ty) => Shown::Of("Option", part(*ty)),
            Shape::Later(ty) => Shown::Of("Later", part(*ty)),
            Shape::Tuple(types) => Shown::Tuple(self.first_parts(types, levels - 1)),
            Shape::Function { parameters, result } => {
                Shown::Function(self.first_parts(parameters, levels - 1), part(*result))
            }
            Shape::Declared(place) => Shown::Declared(*place),
        }
    }

    fn first_parts(&self, types: &[Ty], levels: usize) -> Vec<Shown> {
        let mut parts: Vec<Shown> = types
            .iter()
            .take(PARTS_THAT_ARE_WRITTEN)
            .map(|ty| self.shown(*ty, levels))
            .collect();
        if types.len() > PARTS_THAT_ARE_WRITTEN {
            parts.push(Shown::Word(LEFT_OUT));
        }
        parts
    }

    fn names_of(&self, places: &HashSet<usize>) -> HashMap<usize, String> {
        let declared = || {
            places
                .iter()
                .filter_map(|place| Some((*place, self.declared.get(*place)?)))
        };
        declared()
            .map(|(place, ty)| {
                let alone = declared()
                    .filter(|(_, other)| other.name == ty.name)
                    .count()
                    == 1;
                let name = if alone {
                    ty.name.clone()
                } else {
                    format!("{}::{}", ty.module, ty.name)
                };
                (place, name)
            })
            .collect()
    }

    pub(crate) fn written<const COUNT: usize>(&mut self, types: [Ty; COUNT]) -> [String; COUNT] {
        let resolved = types.map(|ty| self.types.resolved(ty));
        let shown = resolved.map(|ty| self.shown(ty, LEVELS_THAT_ARE_WRITTEN));
        let mut places = HashSet::new();
        for one in &shown {
            declared_in(one, &mut places);
        }
        let names = self.names_of(&places);
        shown.map(|one| text_of(&one, &names))
    }

    pub(crate) fn written_alone(&mut self, ty: Ty) -> String {
        let [text] = self.written([ty]);
        text
    }
}
