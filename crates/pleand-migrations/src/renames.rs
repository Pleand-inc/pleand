use std::collections::{BTreeMap, HashMap};

use pleand_state::{Address, FieldOfAThing, Thing};

use crate::answers::{RefusedRename, Rename, WhyRefused};
use crate::difference::Difference;
use crate::fields::with_each_reference;

#[derive(Default)]
pub(crate) struct Renames {
    new_of: BTreeMap<Address, Address>,
    old_of: HashMap<Address, Address>,
}

#[derive(PartialEq, Eq, Hash)]
struct Content {
    target: String,
    ty: String,
    fields: Vec<(String, FieldOfAThing)>,
}

impl Content {
    fn of(thing: &Thing, fields: Vec<(String, FieldOfAThing)>) -> Self {
        Self {
            target: thing.address.target.clone(),
            ty: thing.ty.clone(),
            fields,
        }
    }
}

impl Renames {
    pub(crate) fn named(
        difference: &Difference,
        named: &[Rename],
    ) -> Result<Self, Vec<RefusedRename>> {
        let mut renames = Self::default();
        let mut refused = Vec::new();
        for rename in named {
            match renames.why_refused(difference, rename) {
                Some(why) => refused.push(RefusedRename {
                    rename: rename.clone(),
                    why,
                }),
                None => renames.insert(rename),
            }
        }
        if refused.is_empty() {
            Ok(renames)
        } else {
            Err(refused)
        }
    }

    fn insert(&mut self, rename: &Rename) {
        self.new_of.insert(rename.from.clone(), rename.to.clone());
        self.old_of.insert(rename.to.clone(), rename.from.clone());
    }

    fn why_refused(&self, difference: &Difference, rename: &Rename) -> Option<WhyRefused> {
        let Rename { from, to } = rename;
        let Some(old) = difference.before(from) else {
            return Some(WhyRefused::OldIsNotHeld);
        };
        if difference.after(from).is_some() {
            return Some(WhyRefused::OldIsStillManaged);
        }
        let Some(new) = difference.after(to) else {
            return Some(WhyRefused::NewIsNotManaged);
        };
        if difference.before(to).is_some() {
            return Some(WhyRefused::NewIsHeldAlready);
        }
        if from.target != to.target {
            return Some(WhyRefused::OtherBlock);
        }
        if old.ty != new.ty {
            return Some(WhyRefused::OtherType {
                old: old.ty.clone(),
                new: new.ty.clone(),
            });
        }
        if self.new_of.contains_key(from) {
            return Some(WhyRefused::OldTwice);
        }
        self.old_of.contains_key(to).then_some(WhyRefused::NewTwice)
    }

    pub(crate) fn holds_the_old(&self, address: &Address) -> bool {
        self.new_of.contains_key(address)
    }

    pub(crate) fn after_them(&self, address: &Address) -> Address {
        self.new_of.get(address).unwrap_or(address).clone()
    }

    pub(crate) fn in_order(&self) -> impl Iterator<Item = (&Address, &Address)> {
        self.new_of.iter()
    }

    pub(crate) fn equal_pairs_beside_them(&self, difference: &Difference) -> Self {
        let old_by_content: HashMap<Content, Address> = difference
            .gone()
            .filter(|thing| !self.holds_the_old(&thing.address))
            .map(|thing| {
                let content = Content::of(thing, thing.fields.clone());
                (content, thing.address.clone())
            })
            .collect();
        let mut old_of = self.old_of.clone();
        let mut pairs = Self::default();
        for thing in difference.new_things() {
            if old_of.contains_key(&thing.address) {
                continue;
            }
            let before_the_renames = with_each_reference(thing, |address| {
                if difference.before(address).is_some() {
                    Some(address.clone())
                } else {
                    old_of.get(address).cloned()
                }
            });
            let old = before_the_renames
                .and_then(|fields| old_by_content.get(&Content::of(thing, fields)));
            if let Some(old) = old {
                old_of.insert(thing.address.clone(), old.clone());
                pairs.insert(&Rename {
                    from: old.clone(),
                    to: thing.address.clone(),
                });
            }
        }
        pairs
    }
}
