use std::collections::HashMap;

use pleand_names::BuiltInFunction;
use pleand_syntax::{
    Entry, EntryKind, Enum, Environment, File, Item as ItemOfAFile, Manage, NamedValue, Struct,
};
use pleand_types::{Presence, Provider, TypeOfAProvider};

use crate::compiler::Compiler;
use crate::instruction::Instruction;
use crate::program::{EntryOfABlock, Function, Item, Step};
use crate::values::{Read, RecordType, Value, Variant, BUILT_IN_VARIANTS};

const BUILT_IN_FUNCTIONS: [BuiltInFunction; 6] = [
    BuiltInFunction::Div,
    BuiltInFunction::Rem,
    BuiltInFunction::Round,
    BuiltInFunction::Range,
    BuiltInFunction::Secret,
    BuiltInFunction::Postgres,
];

pub(crate) fn place_of_a_built_in(function: BuiltInFunction) -> Option<usize> {
    BUILT_IN_FUNCTIONS
        .iter()
        .position(|other| *other == function)
}

fn shown(file: &File, entry: &Entry) -> String {
    match &entry.kind {
        EntryKind::Alone(name) => format!("`{}`", name.text),
        EntryKind::Named(named) => format!("`{}`", named.name.text),
        EntryKind::Spread(_) => format!("`..` on line {}", file.line_of(entry.span.start)),
    }
}

impl Compiler {
    pub(crate) fn built_in_variants(&mut self) {
        for function in BUILT_IN_FUNCTIONS {
            self.add_function(Function::BuiltIn(function));
        }
        for (variant, values) in BUILT_IN_VARIANTS {
            self.variant(variant.name(), values);
        }
    }

    fn variant(&mut self, name: &str, values: usize) -> usize {
        let place = self.program.values.variants.len();
        self.program.values.variants.push(Variant {
            name: name.to_owned(),
            values,
        });
        if values > 0 {
            let maker = self.add_function(Function::Variant(place));
            self.makers.insert(place, maker);
        }
        place
    }

    pub(crate) fn name_of_a_field(&mut self, name: &str) -> usize {
        let next = self.names_of_fields.len();
        *self.names_of_fields.entry(name.to_owned()).or_insert(next)
    }

    fn add_type(&mut self, key: (String, String), ty: RecordType) {
        self.types.insert(key, self.program.values.types.len());
        self.program.values.types.push(ty);
    }

    pub(crate) fn providers(&mut self, providers: &[Provider]) {
        for provider in providers {
            for ty in &provider.types {
                let found = self.type_of_a_provider(&provider.name, ty);
                self.add_type((provider.name.clone(), ty.name.clone()), found);
            }
        }
    }

    fn type_of_a_provider(&mut self, provider: &str, ty: &TypeOfAProvider) -> RecordType {
        let mut found = RecordType {
            name: format!("{provider}::{}", ty.name),
            left_out: Value::LeftOut,
            fields: Vec::new(),
            assigned: Vec::new(),
            reads: HashMap::new(),
        };
        for field in &ty.fields {
            let read = match field.presence {
                Presence::Required => Read::Written(found.fields.len()),
                Presence::Optional => Read::MayBeLeftOut(found.fields.len()),
                Presence::Assigned => Read::Later(found.assigned.len()),
            };
            match field.presence {
                Presence::Required | Presence::Optional => found.fields.push(field.name.clone()),
                Presence::Assigned => found.assigned.push(field.name.clone()),
            }
            found.reads.insert(self.name_of_a_field(&field.name), read);
        }
        found
    }

    pub(crate) fn declarations(&mut self, file: &File) {
        let path = self.path_of_the_file();
        for item in &file.items {
            match item {
                ItemOfAFile::Let(item) => {
                    let place = self.place(item.span);
                    let added = self.add_item(Item {
                        start: 0,
                        place,
                        name: format!("`{}` in {path}", item.name.text),
                    });
                    self.declare(&item.name.text, Instruction::Item(added));
                }
                ItemOfAFile::Function(item) => {
                    let function = self.add_function(Function::Written(0));
                    self.declare(
                        &item.name.text,
                        Instruction::Constant(Value::Function { function, start: 0 }),
                    );
                }
                ItemOfAFile::Struct(item) => self.structure(&path, item),
                ItemOfAFile::Enum(item) => self.enumeration(&path, item),
                ItemOfAFile::Use(_) | ItemOfAFile::Manage(_) | ItemOfAFile::Environment(_) => {}
            }
        }
    }

    fn declare(&mut self, name: &str, instruction: Instruction) {
        let file = self.path_of_the_file();
        self.declared.insert((file, name.to_owned()), instruction);
    }

    fn structure(&mut self, path: &str, item: &Struct) {
        let mut reads = HashMap::new();
        for (place, field) in item.fields.iter().enumerate() {
            reads.insert(self.name_of_a_field(&field.name.text), Read::Written(place));
        }
        self.add_type(
            (path.to_owned(), item.name.text.clone()),
            RecordType {
                name: item.name.text.clone(),
                left_out: Value::NONE,
                fields: item
                    .fields
                    .iter()
                    .map(|field| field.name.text.clone())
                    .collect(),
                assigned: Vec::new(),
                reads,
            },
        );
    }

    fn enumeration(&mut self, path: &str, item: &Enum) {
        for variant in &item.variants {
            let place = self.variant(&variant.name.text, variant.types.len());
            self.variants.insert(
                (
                    path.to_owned(),
                    item.name.text.clone(),
                    variant.name.text.clone(),
                ),
                place,
            );
        }
    }

    pub(crate) fn items(&mut self, file: &File) {
        let path = self.path_of_the_file();
        for item in &file.items {
            match item {
                ItemOfAFile::Let(item) => {
                    let start = self.value_of_an_item(&item.value);
                    let declared = self
                        .declared
                        .get(&(path.clone(), item.name.text.clone()))
                        .copied();
                    if let Some(Instruction::Item(place)) = declared {
                        self.start_item(place, start);
                        self.add_step(Step::Let {
                            name: item.name.text.clone(),
                            item: place,
                        });
                    }
                }
                ItemOfAFile::Function(item) => {
                    let parameters: Vec<_> = item
                        .parameters
                        .iter()
                        .map(|parameter| parameter.name.clone())
                        .collect();
                    let (start, _) = self.body(&parameters, |compiler| {
                        compiler.block(&item.body);
                        compiler.emit(Instruction::Return, item.body.value.span);
                    });
                    let declared = self
                        .declared
                        .get(&(path.clone(), item.name.text.clone()))
                        .copied();
                    if let Some(Instruction::Constant(Value::Function { function, .. })) = declared
                    {
                        self.start_function(function, start);
                    }
                }
                ItemOfAFile::Manage(item) => self.manage(file, item),
                ItemOfAFile::Environment(item) => self.environment(item),
                ItemOfAFile::Use(_) | ItemOfAFile::Struct(_) | ItemOfAFile::Enum(_) => {}
            }
        }
    }

    fn start_item(&mut self, item: usize, start: usize) {
        if let Some(item) = self.program.items.get_mut(item) {
            item.start = start;
        }
    }

    pub(crate) fn start_function(&mut self, function: usize, start: usize) {
        if let Some(function) = self.program.functions.get_mut(function) {
            *function = Function::Written(start);
        }
    }

    fn manage(&mut self, file: &File, manage: &Manage) {
        let entries = manage
            .entries
            .iter()
            .map(|entry| {
                let shown = shown(file, entry);
                let path = self.path_of_the_file();
                self.entry(
                    entry,
                    format!("{shown} of `{}` in {path}", manage.target.text),
                )
            })
            .collect();
        let block = self.block_of(&manage.target, entries);
        self.add_step(Step::Manage(block));
    }

    fn entry(&mut self, entry: &Entry, shown: String) -> EntryOfABlock {
        let start = match &entry.kind {
            EntryKind::Alone(name) => self.value_of_a_name(name),
            EntryKind::Named(named) => self.value_of_an_item(&named.value),
            EntryKind::Spread(value) => self.value_of_an_item(value),
        };
        let whole = self.place(entry.span);
        let item = self.add_item(Item {
            start,
            place: whole,
            name: shown,
        });
        match &entry.kind {
            EntryKind::Alone(name) => EntryOfABlock::Named {
                name: name.text.clone(),
                place: self.place(name.span),
                place_of_the_value: self.place(name.span),
                item,
            },
            EntryKind::Named(named) => EntryOfABlock::Named {
                name: named.name.text.clone(),
                place: self.place(named.name.span),
                place_of_the_value: self.place(named.value.span),
                item,
            },
            EntryKind::Spread(value) => EntryOfABlock::Spread {
                place: self.place(value.span),
                item,
            },
        }
    }

    fn environment(&mut self, environment: &Environment) {
        let entries = environment
            .entries
            .iter()
            .map(|entry| self.entry_of_an_environment(environment, entry))
            .collect();
        let block = self.block_of(&environment.name, entries);
        self.add_step(Step::Environment(block));
    }

    fn entry_of_an_environment(
        &mut self,
        environment: &Environment,
        entry: &NamedValue,
    ) -> EntryOfABlock {
        let start = self.value_of_an_item(&entry.value);
        let whole = self.place(entry.span);
        let item = self.add_item(Item {
            start,
            place: whole,
            name: format!(
                "`{}` of `{}` in {}",
                entry.name.text,
                environment.name.text,
                self.path_of_the_file()
            ),
        });
        EntryOfABlock::Named {
            name: entry.name.text.clone(),
            place: self.place(entry.name.span),
            place_of_the_value: self.place(entry.value.span),
            item,
        }
    }
}
