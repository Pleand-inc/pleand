use std::collections::{HashMap, HashSet};

use crate::types::{Shape, Ty, Types, UNKNOWN};

pub(crate) enum Clash {
    Types,
    HoldsItself,
}

impl Types {
    pub(crate) fn open(&mut self) -> Ty {
        let place = self.bindings.len();
        self.bindings.push(None);
        self.of(Shape::Open(place))
    }

    fn binding(&self, ty: Ty) -> Option<Ty> {
        let Shape::Open(place) = self.shape(ty) else {
            return None;
        };
        self.bindings.get(*place).copied().flatten()
    }

    pub(crate) fn head(&self, ty: Ty) -> Ty {
        let mut head = ty;
        while let Some(bound) = self.binding(head) {
            head = bound;
        }
        head
    }

    pub(crate) fn shape_of_the_head(&self, ty: Ty) -> Shape {
        self.shape(self.head(ty)).clone()
    }

    fn below(&self, ty: Ty) -> Vec<Ty> {
        if !self.is_open(ty) {
            return Vec::new();
        }
        self.binding(ty)
            .map_or_else(|| self.shape(ty).parts(), |bound| vec![bound])
    }

    fn open_in(&self, ty: Ty) -> Vec<usize> {
        let mut found = Vec::new();
        let mut seen = HashSet::new();
        let mut waiting = vec![ty];
        while let Some(ty) = waiting.pop() {
            if !seen.insert(ty) {
                continue;
            }
            let below = self.below(ty);
            if let (Shape::Open(place), []) = (self.shape(ty), below.as_slice()) {
                found.push(*place);
            }
            waiting.extend(below);
        }
        found
    }

    pub(crate) fn resolved(&mut self, ty: Ty) -> Ty {
        let mut done: HashMap<Ty, Ty> = HashMap::new();
        let mut waiting = vec![ty];
        while let Some(top) = waiting.last().copied() {
            let left: Vec<Ty> = self
                .below(top)
                .into_iter()
                .filter(|part| !done.contains_key(part))
                .collect();
            if !left.is_empty() {
                waiting.extend(left);
                continue;
            }
            waiting.pop();
            let built = match self.binding(top) {
                Some(bound) => {
                    let built = done.get(&bound).copied().unwrap_or(bound);
                    self.shorten(top, built);
                    built
                }
                None => self.with_parts(top, |part| done.get(&part).copied().unwrap_or(part)),
            };
            done.insert(top, built);
        }
        done.get(&ty).copied().unwrap_or(ty)
    }

    fn shorten(&mut self, open: Ty, ty: Ty) {
        if let Shape::Open(place) = *self.shape(open) {
            if let Some(binding) = self.bindings.get_mut(place) {
                *binding = Some(ty);
            }
        }
    }

    fn bind(&mut self, place: usize, ty: Ty) -> Result<(), Clash> {
        if self.open_in(ty).contains(&place) {
            return Err(Clash::HoldsItself);
        }
        if let Some(binding) = self.bindings.get_mut(place) {
            *binding = Some(ty);
        }
        Ok(())
    }

    pub(crate) fn close(&mut self, ty: Ty) {
        for place in self.open_in(ty) {
            if let Some(binding) = self.bindings.get_mut(place) {
                *binding = Some(UNKNOWN);
            }
        }
    }

    pub(crate) fn make_one(&mut self, one: Ty, other: Ty) -> Result<(), Clash> {
        let mut seen = HashSet::new();
        let mut pairs = vec![(one, other)];
        while let Some((one, other)) = pairs.pop() {
            let (one, other) = (self.head(one), self.head(other));
            if one == other || !seen.insert((one, other)) {
                continue;
            }
            match (self.shape(one).clone(), self.shape(other).clone()) {
                (Shape::Unknown, _) => self.close(other),
                (_, Shape::Unknown) => self.close(one),
                (Shape::Open(place), _) => self.bind(place, other)?,
                (_, Shape::Open(place)) => self.bind(place, one)?,
                (Shape::List(one), Shape::List(other))
                | (Shape::Option(one), Shape::Option(other))
                | (Shape::Later(one), Shape::Later(other)) => pairs.push((one, other)),
                (Shape::Tuple(one), Shape::Tuple(other)) if one.len() == other.len() => {
                    pairs.extend(one.into_iter().zip(other).rev());
                }
                (
                    Shape::Function { parameters, result },
                    Shape::Function {
                        parameters: others,
                        result: other,
                    },
                ) if parameters.len() == others.len() => {
                    pairs.push((result, other));
                    pairs.extend(parameters.into_iter().zip(others).rev());
                }
                _ => return Err(Clash::Types),
            }
        }
        Ok(())
    }
}
