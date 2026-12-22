use pleand_names::{BuiltIn, BuiltInType, Meaning, ProjectFile};
use pleand_syntax::{Enum, File, Function, Item, Path, Struct, Type, TypeKind};

use crate::checker::Checker;
use crate::fault::Problem;
use crate::provider::{Kind, Presence, Provider, TypeOfAField};
use crate::types::{Shape, Ty, BOOL, DECIMAL, INT, ON_DRIFT, RECORDS, SECRET, TEXT, UNKNOWN};

#[derive(Debug, Clone)]
pub(crate) struct FieldOfAThing {
    pub(crate) name: String,
    pub(crate) ty: Ty,
    pub(crate) presence: Presence,
}

#[derive(Debug, Clone)]
pub(crate) enum Body {
    Struct(Vec<(String, Ty)>),
    Enum(Vec<(String, Vec<Ty>)>),
    Provided {
        kind: Kind,
        fields: Vec<FieldOfAThing>,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct Declared {
    pub(crate) module: String,
    pub(crate) name: String,
    pub(crate) body: Body,
}

pub(crate) fn module_of(path: &str) -> String {
    path.strip_suffix(".pleand")
        .unwrap_or(path)
        .replace('/', "::")
}

pub(crate) fn joined(path: &Path) -> String {
    let names: Vec<&str> = path.names.iter().map(|name| name.text.as_str()).collect();
    names.join("::")
}

impl Checker {
    pub(crate) fn providers(&mut self, providers: &[Provider]) {
        for provider in providers {
            for ty in &provider.types {
                self.declare(
                    &provider.name,
                    Declared {
                        module: provider.name.clone(),
                        name: ty.name.clone(),
                        body: Body::Provided {
                            kind: ty.kind,
                            fields: Vec::new(),
                        },
                    },
                );
            }
        }
        for provider in providers {
            for ty in &provider.types {
                let fields = ty
                    .fields
                    .iter()
                    .map(|field| FieldOfAThing {
                        name: field.name.clone(),
                        ty: self.type_of_a_field(&provider.name, &field.ty),
                        presence: field.presence,
                    })
                    .collect();
                let body = Body::Provided {
                    kind: ty.kind,
                    fields,
                };
                let place = self.declared_type(&provider.name, &ty.name);
                self.describe(place, body);
            }
        }
    }

    fn type_of_a_field(&mut self, provider: &str, ty: &TypeOfAField) -> Ty {
        match ty {
            TypeOfAField::Text => TEXT,
            TypeOfAField::Int => INT,
            TypeOfAField::Bool => BOOL,
            TypeOfAField::Secret => SECRET,
            TypeOfAField::OfTheProvider(name) => self.named_type(provider, name),
        }
    }

    fn named_type(&mut self, module: &str, name: &str) -> Ty {
        match self.declared_type(module, name) {
            Some(place) => self.types.of(Shape::Declared(place)),
            None => UNKNOWN,
        }
    }

    fn describe(&mut self, place: Option<usize>, body: Body) {
        if let Some(declared) = place.and_then(|place| self.declared.get_mut(place)) {
            declared.body = body;
        }
    }

    pub(crate) fn names_of_the_types(&mut self, file: &ProjectFile) {
        for item in &file.tree.items {
            let (name, body) = match item {
                Item::Struct(record) => (&record.name.text, Body::Struct(Vec::new())),
                Item::Enum(enumeration) => (&enumeration.name.text, Body::Enum(Vec::new())),
                Item::Use(_)
                | Item::Let(_)
                | Item::Function(_)
                | Item::Manage(_)
                | Item::Environment(_) => continue,
            };
            self.declare(
                &file.path,
                Declared {
                    module: module_of(&file.path),
                    name: name.clone(),
                    body,
                },
            );
        }
    }

    pub(crate) fn declarations(&mut self, tree: &File) {
        for item in &tree.items {
            match item {
                Item::Struct(record) => self.declared_struct(record),
                Item::Enum(enumeration) => self.declared_enum(enumeration),
                Item::Function(function) => self.declared_function(function),
                Item::Let(line) => {
                    if let Some(ty) = &line.ty {
                        let ty = self.ty(ty);
                        self.give(&line.name.text, ty);
                    }
                }
                Item::Use(_) | Item::Manage(_) | Item::Environment(_) => {}
            }
        }
    }

    fn declared_struct(&mut self, record: &Struct) {
        let fields = record
            .fields
            .iter()
            .map(|field| (field.name.text.clone(), self.ty(&field.ty)))
            .collect();
        let place = self.declared_type(&self.file, &record.name.text);
        self.describe(place, Body::Struct(fields));
    }

    fn declared_enum(&mut self, enumeration: &Enum) {
        let variants = enumeration
            .variants
            .iter()
            .map(|variant| (variant.name.text.clone(), self.all(&variant.types)))
            .collect();
        let place = self.declared_type(&self.file, &enumeration.name.text);
        self.describe(place, Body::Enum(variants));
    }

    fn declared_function(&mut self, function: &Function) {
        let parameters: Vec<Ty> = function
            .parameters
            .iter()
            .map(|parameter| self.ty(&parameter.ty))
            .collect();
        let result = self.ty(&function.result);
        let ty = self.types.function(&parameters, result);
        self.give(&function.name.text, ty);
    }

    fn all(&mut self, types: &[Type]) -> Vec<Ty> {
        types.iter().map(|ty| self.ty(ty)).collect()
    }

    pub(crate) fn ty(&mut self, ty: &Type) -> Ty {
        match &ty.kind {
            TypeKind::Named { path, arguments } => {
                let given = self.all(arguments);
                let Some(meaning) = self.meaning(path.span.start) else {
                    return UNKNOWN;
                };
                let (takes, found) = self.type_of_a_meaning(&meaning, &given);
                if takes == given.len() {
                    return found;
                }
                self.fault(
                    Problem::CountOfTypes {
                        name: joined(path),
                        takes,
                        given: given.len(),
                    },
                    ty.span,
                )
            }
            TypeKind::Tuple(types) => {
                let parts = self.all(types);
                self.types.of(Shape::Tuple(parts))
            }
            TypeKind::Function { parameters, result } => {
                let parameters = self.all(parameters);
                let result = self.ty(result);
                self.types.function(&parameters, result)
            }
        }
    }

    fn type_of_a_meaning(&mut self, meaning: &Meaning, given: &[Ty]) -> (usize, Ty) {
        let part = given.first().copied().unwrap_or(UNKNOWN);
        match meaning {
            Meaning::BuiltIn(BuiltIn::Type(ty)) => match ty {
                BuiltInType::Text => (0, TEXT),
                BuiltInType::Int => (0, INT),
                BuiltInType::Decimal => (0, DECIMAL),
                BuiltInType::Bool => (0, BOOL),
                BuiltInType::Secret => (0, SECRET),
                BuiltInType::Records => (0, RECORDS),
                BuiltInType::OnDrift => (0, ON_DRIFT),
                BuiltInType::List => (1, self.types.list(part)),
                BuiltInType::Option => (1, self.types.option(part)),
                BuiltInType::Later => (1, self.types.of(Shape::Later(part))),
            },
            Meaning::Item { file, name } => (0, self.named_type(file, name)),
            Meaning::TypeOfAProvider { provider, name } => (0, self.named_type(provider, name)),
            Meaning::BuiltIn(BuiltIn::Variant(_) | BuiltIn::Function(_))
            | Meaning::Variant { .. }
            | Meaning::Parameter { .. }
            | Meaning::Line { .. }
            | Meaning::NameOfAPattern { .. } => (given.len(), UNKNOWN),
        }
    }
}
