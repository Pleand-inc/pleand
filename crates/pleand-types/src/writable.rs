use std::collections::HashSet;

use pleand_names::{groups_with_those_they_use_first, ProjectFile};
use pleand_syntax::Item;

use crate::checker::Checker;
use crate::declared::Body;
use crate::fault::Problem;
use crate::types::{Shape, Ty};

struct Way {
    of: usize,
    missing: usize,
}

impl Checker {
    fn needed_for(&self, types: &[Ty]) -> HashSet<usize> {
        let mut needed = HashSet::new();
        let mut waiting = types.to_vec();
        while let Some(ty) = waiting.pop() {
            match self.types.shape(ty) {
                Shape::Declared(place) => {
                    needed.insert(*place);
                }
                Shape::Tuple(parts) => waiting.extend(parts),
                Shape::Unknown
                | Shape::Open(_)
                | Shape::Text
                | Shape::Int
                | Shape::Decimal
                | Shape::Bool
                | Shape::Secret
                | Shape::Records
                | Shape::OnDrift
                | Shape::List(_)
                | Shape::Option(_)
                | Shape::Later(_)
                | Shape::Function { .. } => {}
            }
        }
        needed
    }

    fn ways_of(&self, body: &Body) -> Vec<HashSet<usize>> {
        match body {
            Body::Struct(fields) => {
                let types: Vec<Ty> = fields.iter().map(|(_, ty)| *ty).collect();
                vec![self.needed_for(&types)]
            }
            Body::Enum(variants) => variants
                .iter()
                .map(|(_, types)| self.needed_for(types))
                .collect(),
            Body::Provided { .. } => vec![HashSet::new()],
        }
    }

    fn places_without_a_value(&self) -> HashSet<usize> {
        let mut ways = Vec::new();
        let mut users: Vec<Vec<usize>> = vec![Vec::new(); self.declared.len()];
        let mut written = Vec::new();
        for (of, declared) in self.declared.iter().enumerate() {
            for needed in self.ways_of(&declared.body) {
                if needed.is_empty() {
                    written.push(of);
                }
                for place in &needed {
                    if let Some(users) = users.get_mut(*place) {
                        users.push(ways.len());
                    }
                }
                ways.push(Way {
                    of,
                    missing: needed.len(),
                });
            }
        }
        let mut without: HashSet<usize> = (0..self.declared.len()).collect();
        while let Some(place) = written.pop() {
            if !without.remove(&place) {
                continue;
            }
            for user in users.get(place).into_iter().flatten() {
                if let Some(way) = ways.get_mut(*user) {
                    way.missing -= 1;
                    if way.missing == 0 {
                        written.push(way.of);
                    }
                }
            }
        }
        without
    }

    fn places_that_hold_themselves(&self, among: &HashSet<usize>) -> HashSet<usize> {
        let edges: Vec<(usize, usize)> = self
            .declared
            .iter()
            .enumerate()
            .filter(|(place, _)| among.contains(place))
            .flat_map(|(place, declared)| {
                self.ways_of(&declared.body)
                    .into_iter()
                    .flatten()
                    .map(move |needed| (place, needed))
            })
            .filter(|(_, needed)| among.contains(needed))
            .collect();
        let mut held: HashSet<usize> = edges
            .iter()
            .filter(|(place, needed)| place == needed)
            .map(|(place, _)| *place)
            .collect();
        held.extend(
            groups_with_those_they_use_first(self.declared.len(), &edges)
                .into_iter()
                .filter(|group| group.len() > 1)
                .flatten(),
        );
        held
    }

    pub(crate) fn types_without_a_value(&mut self, files: &[&ProjectFile]) {
        let held = self.places_that_hold_themselves(&self.places_without_a_value());
        for file in files {
            self.file.clone_from(&file.path);
            for item in &file.tree.items {
                let name = match item {
                    Item::Struct(record) => &record.name,
                    Item::Enum(enumeration) => &enumeration.name,
                    Item::Use(_)
                    | Item::Let(_)
                    | Item::Function(_)
                    | Item::Manage(_)
                    | Item::Environment(_) => continue,
                };
                let place = self.declared_type(&file.path, &name.text);
                if place.is_some_and(|place| held.contains(&place)) {
                    self.fault(Problem::NoValue(name.text.clone()), name.span);
                }
            }
        }
    }
}
