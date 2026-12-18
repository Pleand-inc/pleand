use std::collections::HashMap;

use pleand_syntax::{File, Item, Keyword, Name};

use crate::built_in::BuiltIn;
use crate::fault::{Fault, Problem};
use crate::meaning::Meaning;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFile {
    pub path: String,
    pub tree: File,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    pub name: String,
    pub types: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Value,
    Function,
    Struct,
    Enum,
}

struct Declared {
    kind: Kind,
    variants: Vec<String>,
}

pub(crate) struct Facts {
    pub(crate) path: String,
    pub(crate) module: Option<String>,
    items: HashMap<String, Declared>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    File(usize),
    Provider(usize),
}

pub(crate) struct Variants {
    pub(crate) enumeration: String,
    pub(crate) variants: Vec<(String, Meaning)>,
}

pub(crate) struct Project {
    pub(crate) files: Vec<Facts>,
    modules: HashMap<String, usize>,
    paths: HashMap<String, usize>,
    providers: Vec<Provider>,
}

pub(crate) fn is_lower(text: &str) -> bool {
    text.starts_with(|character: char| character.is_ascii_lowercase() || character == '_')
}

fn is_name_of_a_module(part: &str) -> bool {
    is_lower(part)
        && part
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
        && Keyword::of(part).is_none()
}

fn module_of(path: &str, providers: &[Provider]) -> (Option<String>, Vec<Problem>) {
    let stem = path.strip_suffix(".pleand").unwrap_or(path);
    let parts: Vec<&str> = stem.split('/').collect();
    let mut problems: Vec<Problem> = parts
        .iter()
        .filter(|part| !is_name_of_a_module(part))
        .map(|part| Problem::PartOfAPath((*part).to_owned()))
        .collect();
    if let Some(top) = parts
        .first()
        .filter(|top| providers.iter().any(|provider| provider.name == **top))
    {
        problems.push(Problem::ModuleOfAProvider((*top).to_owned()));
    }
    let module = problems.is_empty().then(|| parts.join("::"));
    (module, problems)
}

fn declared(name: &Name, kind: Kind, variants: Vec<String>) -> (String, Declared) {
    (name.text.clone(), Declared { kind, variants })
}

fn items_of(tree: &File) -> HashMap<String, Declared> {
    let mut items = HashMap::new();
    for item in &tree.items {
        let (name, facts) = match item {
            Item::Let(line) => declared(&line.name, Kind::Value, Vec::new()),
            Item::Function(function) => declared(&function.name, Kind::Function, Vec::new()),
            Item::Struct(record) => declared(&record.name, Kind::Struct, Vec::new()),
            Item::Enum(enumeration) => declared(
                &enumeration.name,
                Kind::Enum,
                enumeration
                    .variants
                    .iter()
                    .map(|variant| variant.name.text.clone())
                    .collect(),
            ),
            Item::Use(_) | Item::Manage(_) | Item::Environment(_) => continue,
        };
        items.entry(name).or_insert(facts);
    }
    items
}

impl Project {
    pub(crate) fn of(files: &[&ProjectFile], providers: &[Provider]) -> (Self, Vec<Fault>) {
        let mut faults = Vec::new();
        let mut facts = Vec::new();
        for file in files {
            let (module, problems) = module_of(&file.path, providers);
            faults.extend(problems.into_iter().map(|problem| Fault {
                file: file.path.clone(),
                problem,
                span: None,
            }));
            facts.push(Facts {
                path: file.path.clone(),
                module,
                items: items_of(&file.tree),
            });
        }
        let modules = facts
            .iter()
            .enumerate()
            .filter_map(|(index, file)| Some((file.module.clone()?, index)))
            .collect();
        let paths = facts
            .iter()
            .enumerate()
            .map(|(index, file)| (file.path.clone(), index))
            .collect();
        let project = Self {
            files: facts,
            modules,
            paths,
            providers: providers.to_vec(),
        };
        (project, faults)
    }

    pub(crate) fn place_of(&self, module: &str) -> Option<Place> {
        self.providers
            .iter()
            .position(|provider| provider.name == module)
            .map(Place::Provider)
            .or_else(|| self.modules.get(module).copied().map(Place::File))
    }

    pub(crate) fn gives(&self, place: Place, name: &str) -> Option<Meaning> {
        match place {
            Place::File(index) => {
                let file = self.files.get(index)?;
                file.items.get(name).map(|_| Meaning::Item {
                    file: file.path.clone(),
                    name: name.to_owned(),
                })
            }
            Place::Provider(index) => {
                let provider = self.providers.get(index)?;
                provider
                    .types
                    .iter()
                    .any(|ty| ty == name)
                    .then(|| Meaning::TypeOfAProvider {
                        provider: provider.name.clone(),
                        name: name.to_owned(),
                    })
            }
        }
    }

    fn declared(&self, file: &str, name: &str) -> Option<&Declared> {
        let index = self.paths.get(file)?;
        self.files.get(*index)?.items.get(name)
    }

    pub(crate) fn variants_of(&self, meaning: &Meaning) -> Option<Variants> {
        match meaning {
            Meaning::BuiltIn(BuiltIn::Type(ty)) => {
                let variants = ty.variants();
                (!variants.is_empty()).then(|| Variants {
                    enumeration: ty.name().to_owned(),
                    variants: variants
                        .into_iter()
                        .map(|variant| {
                            (
                                variant.name().to_owned(),
                                Meaning::BuiltIn(BuiltIn::Variant(variant)),
                            )
                        })
                        .collect(),
                })
            }
            Meaning::Item { file, name } => {
                let declared = self
                    .declared(file, name)
                    .filter(|declared| declared.kind == Kind::Enum)?;
                Some(Variants {
                    enumeration: name.clone(),
                    variants: declared
                        .variants
                        .iter()
                        .map(|variant| {
                            (
                                variant.clone(),
                                Meaning::Variant {
                                    file: file.clone(),
                                    enumeration: name.clone(),
                                    name: variant.clone(),
                                },
                            )
                        })
                        .collect(),
                })
            }
            Meaning::BuiltIn(BuiltIn::Variant(_) | BuiltIn::Function(_))
            | Meaning::TypeOfAProvider { .. }
            | Meaning::Variant { .. }
            | Meaning::Parameter { .. }
            | Meaning::Line { .. }
            | Meaning::NameOfAPattern { .. } => None,
        }
    }
}
