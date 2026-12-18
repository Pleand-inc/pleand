use std::collections::HashMap;

use pleand_names::{groups_with_those_they_use_first, Meaning, ProjectFile};
use pleand_syntax::{Item, Name, Path, Span, Type, TypeKind};

use crate::checker::Checker;
use crate::fault::Problem;

struct Mention {
    file: String,
    by: usize,
    of: usize,
    name: String,
    span: Span,
    in_the_parameters_of_a_function: bool,
}

fn declaration(item: &Item) -> Option<(&Name, Vec<&Type>)> {
    match item {
        Item::Struct(record) => {
            let types = record.fields.iter().map(|field| &field.ty).collect();
            Some((&record.name, types))
        }
        Item::Enum(enumeration) => {
            let types = enumeration
                .variants
                .iter()
                .flat_map(|variant| &variant.types)
                .collect();
            Some((&enumeration.name, types))
        }
        Item::Use(_)
        | Item::Let(_)
        | Item::Function(_)
        | Item::Manage(_)
        | Item::Environment(_) => None,
    }
}

fn places_of_the_declared(files: &[ProjectFile]) -> HashMap<(String, String), usize> {
    files
        .iter()
        .flat_map(|file| {
            file.tree
                .items
                .iter()
                .filter_map(declaration)
                .map(|(name, _)| (file.path.clone(), name.text.clone()))
        })
        .enumerate()
        .map(|(place, declared)| (declared, place))
        .collect()
}

fn paths_in(ty: &Type) -> Vec<(&Path, bool)> {
    let mut paths = Vec::new();
    let mut waiting = vec![(ty, false)];
    while let Some((ty, in_parameters)) = waiting.pop() {
        match &ty.kind {
            TypeKind::Named { path, arguments } => {
                paths.push((path, in_parameters));
                waiting.extend(arguments.iter().map(|argument| (argument, in_parameters)));
            }
            TypeKind::Tuple(types) => {
                waiting.extend(types.iter().map(|ty| (ty, in_parameters)));
            }
            TypeKind::Function { parameters, result } => {
                waiting.extend(parameters.iter().map(|parameter| (parameter, true)));
                waiting.push((result, in_parameters));
            }
        }
    }
    paths
}

impl Checker {
    fn mentions(
        &mut self,
        files: &[ProjectFile],
        places: &HashMap<(String, String), usize>,
    ) -> Vec<Mention> {
        let place = |file: &str, name: &str| places.get(&(file.to_owned(), name.to_owned()));
        let mut mentions = Vec::new();
        for file in files {
            self.file.clone_from(&file.path);
            for (name, types) in file.tree.items.iter().filter_map(declaration) {
                let Some(by) = place(&file.path, &name.text) else {
                    continue;
                };
                for (path, in_the_parameters_of_a_function) in types.into_iter().flat_map(paths_in)
                {
                    let Some(Meaning::Item { file, name }) = self.meaning(path.span.start) else {
                        continue;
                    };
                    if let Some(of) = place(file, name) {
                        mentions.push(Mention {
                            file: self.file.clone(),
                            by: *by,
                            of: *of,
                            name: name.clone(),
                            span: path.span,
                            in_the_parameters_of_a_function,
                        });
                    }
                }
            }
        }
        mentions
    }

    pub(crate) fn types_in_their_own_parameters(&mut self, files: &[ProjectFile]) {
        let places = places_of_the_declared(files);
        let mentions = self.mentions(files, &places);
        let edges: Vec<(usize, usize)> = mentions
            .iter()
            .map(|mention| (mention.by, mention.of))
            .collect();
        let group_of: HashMap<usize, usize> =
            groups_with_those_they_use_first(places.len(), &edges)
                .into_iter()
                .enumerate()
                .flat_map(|(group, members)| members.into_iter().map(move |member| (member, group)))
                .collect();
        for mention in mentions {
            let hold_each_other = group_of.get(&mention.by) == group_of.get(&mention.of);
            if mention.in_the_parameters_of_a_function && hold_each_other {
                self.file = mention.file;
                self.fault(Problem::InAParameterOfAFunction(mention.name), mention.span);
            }
        }
    }
}
