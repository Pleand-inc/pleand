use std::collections::HashMap;

use pleand_state::{Address, FieldOfAThing, Thing};

use crate::fields::value_in;
use crate::misfit::{Misfit, OtherValue};
use crate::operation::{Change, Operation, ThingOfAMigration};
use crate::timeline::Timeline;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Value {
    Text(String),
    Int(i64),
    Bool(bool),
    Secret(String),
    Thing(usize),
}

#[derive(Default)]
pub(crate) struct Life {
    pub(crate) ty: String,
    pub(crate) addresses: Timeline<Address>,
    pub(crate) fields: Vec<(String, Timeline<Value>)>,
    references_to_it: usize,
}

#[derive(Default)]
pub(crate) struct Lives {
    list: Vec<Life>,
    places: HashMap<Address, Timeline<usize>>,
    named: Vec<Vec<usize>>,
}

impl Value {
    pub(crate) fn given(
        &self,
        address_of: impl Fn(usize) -> Option<Address>,
    ) -> Option<FieldOfAThing> {
        Some(match self {
            Self::Text(text) => FieldOfAThing::Text(text.clone()),
            Self::Int(number) => FieldOfAThing::Int(*number),
            Self::Bool(value) => FieldOfAThing::Bool(*value),
            Self::Secret(name) => FieldOfAThing::Secret(name.clone()),
            Self::Thing(id) => FieldOfAThing::Reference(address_of(*id)?),
        })
    }
}

impl Life {
    fn field(&self, name: &str) -> Option<&Value> {
        let (_, values) = self.fields.iter().find(|(field, _)| field == name)?;
        values.now()
    }

    fn set_field(&mut self, moment: usize, (name, value): (&str, Option<Value>)) {
        if let Some((_, values)) = self.fields.iter_mut().find(|(field, _)| field == name) {
            values.set(moment, value);
            return;
        }
        let mut values = Timeline::default();
        values.set(moment, value);
        self.fields.push((name.to_owned(), values));
    }
}

impl Lives {
    pub(crate) fn begin_a_migration(&mut self) {
        self.named.push(Vec::new());
    }

    pub(crate) fn moment(&self) -> usize {
        self.named.len()
    }

    pub(crate) fn life(&self, id: usize) -> Option<&Life> {
        self.list.get(id)
    }

    pub(crate) fn named_by_the_migration_before(&self, moment: usize) -> &[usize] {
        moment
            .checked_sub(1)
            .and_then(|place| self.named.get(place))
            .map_or(&[], Vec::as_slice)
    }

    pub(crate) fn id_at(&self, address: &Address, moment: usize) -> Option<usize> {
        self.places.get(address)?.at(moment).copied()
    }

    pub(crate) fn is_there(&self, id: usize, moment: usize) -> bool {
        self.life(id)
            .is_some_and(|life| life.addresses.at(moment).is_some())
    }

    pub(crate) fn id_made_at(&self, address: &Address, moment: usize) -> Option<usize> {
        self.id_at(address, moment)
            .filter(|id| self.moment_of_the_making_of(*id) == Some(moment))
    }

    pub(crate) fn moment_of_the_making_of(&self, id: usize) -> Option<usize> {
        self.life(id)?.addresses.first_moment()
    }

    pub(crate) fn ids_at(&self, moment: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.list.len()).filter(move |id| self.is_there(*id, moment))
    }

    fn id_now_at(&self, address: &Address) -> Option<usize> {
        self.places.get(address)?.now().copied()
    }

    fn address_now_of(&self, id: usize) -> Option<&Address> {
        self.life(id)?.addresses.now()
    }

    fn named_thing_at(&mut self, address: &Address) -> Result<usize, Misfit> {
        let id = self
            .id_now_at(address)
            .ok_or_else(|| Misfit::NothingIsThere(address.clone()))?;
        self.name(id);
        Ok(id)
    }

    fn name(&mut self, id: usize) {
        if let Some(named) = self.named.last_mut() {
            named.push(id);
        }
    }

    fn is_free(&self, address: &Address) -> Result<(), Misfit> {
        match self.id_now_at(address) {
            Some(_) => Err(Misfit::AddressIsTaken(address.clone())),
            None => Ok(()),
        }
    }

    fn leave(&mut self, address: &Address) {
        let moment = self.moment();
        if let Some(things) = self.places.get_mut(address) {
            things.set(moment, None);
        }
    }

    fn put(&mut self, id: usize, address: &Address) {
        let moment = self.moment();
        let things = self.places.entry(address.clone()).or_default();
        things.set(moment, Some(id));
        self.set_address(id, Some(address.clone()));
    }

    fn set_address(&mut self, id: usize, address: Option<Address>) {
        let moment = self.moment();
        if let Some(life) = self.list.get_mut(id) {
            life.addresses.set(moment, address);
        }
    }

    fn held(&self, given: &FieldOfAThing) -> Result<Value, Misfit> {
        Ok(match given {
            FieldOfAThing::Text(text) => Value::Text(text.clone()),
            FieldOfAThing::Int(number) => Value::Int(*number),
            FieldOfAThing::Bool(value) => Value::Bool(*value),
            FieldOfAThing::Secret(name) => Value::Secret(name.clone()),
            FieldOfAThing::Reference(address) => Value::Thing(
                self.id_now_at(address)
                    .ok_or_else(|| Misfit::ReferenceToNothing(address.clone()))?,
            ),
        })
    }

    fn given(&self, held: &Value) -> Option<FieldOfAThing> {
        held.given(|id| self.address_now_of(id).cloned())
    }

    fn fields_now_of(&self, id: usize) -> Vec<(String, FieldOfAThing)> {
        let fields = self.life(id).map_or(&[][..], |life| &life.fields);
        fields
            .iter()
            .filter_map(|(name, values)| Some((name.clone(), self.given(values.now()?)?)))
            .collect()
    }

    fn set_field(&mut self, id: usize, (name, value): (&str, Option<Value>)) {
        let before = self.life(id).and_then(|life| life.field(name)).cloned();
        if let Some(Value::Thing(left)) = before {
            if let Some(life) = self.list.get_mut(left) {
                life.references_to_it -= 1;
            }
        }
        if let Some(Value::Thing(other)) = &value {
            if let Some(life) = self.list.get_mut(*other) {
                life.references_to_it += 1;
            }
        }
        let moment = self.moment();
        if let Some(life) = self.list.get_mut(id) {
            life.set_field(moment, (name, value));
        }
    }

    pub(crate) fn carry_out(&mut self, operation: &Operation) -> Result<(), Misfit> {
        match operation {
            Operation::Rename { from, to } => self.rename(from, to),
            Operation::Create(thing) => self.create(thing),
            Operation::Update { address, changes } => self.update(address, changes),
            Operation::Delete(thing) => self.delete(thing),
        }
    }

    fn rename(&mut self, from: &Address, to: &Address) -> Result<(), Misfit> {
        let id = self.named_thing_at(from)?;
        self.is_free(to)?;
        self.leave(from);
        self.put(id, to);
        Ok(())
    }

    fn create(&mut self, thing: &ThingOfAMigration) -> Result<(), Misfit> {
        self.is_free(&thing.address)?;
        let fields = thing
            .fields
            .iter()
            .map(|(name, value)| Ok((name, self.held(value)?)))
            .collect::<Result<Vec<_>, Misfit>>()?;
        let id = self.list.len();
        self.list.push(Life {
            ty: thing.ty.clone(),
            ..Life::default()
        });
        self.name(id);
        self.put(id, &thing.address);
        for (name, value) in fields {
            self.set_field(id, (name, Some(value)));
        }
        Ok(())
    }

    fn update(&mut self, address: &Address, changes: &[Change]) -> Result<(), Misfit> {
        let id = self.named_thing_at(address)?;
        for change in changes {
            let held = self
                .life(id)
                .and_then(|life| life.field(&change.field))
                .and_then(|value| self.given(value));
            if held != change.before {
                return Err(Misfit::OtherValue(Box::new(OtherValue {
                    address: address.clone(),
                    field: change.field.clone(),
                    held,
                    given: change.before.clone(),
                })));
            }
            let after = change.after.as_ref().map(|value| self.held(value));
            self.set_field(id, (&change.field, after.transpose()?));
        }
        Ok(())
    }

    fn delete(&mut self, thing: &ThingOfAMigration) -> Result<(), Misfit> {
        let address = &thing.address;
        let id = self.named_thing_at(address)?;
        let held = self.life(id).map_or("", |life| &life.ty);
        if held != thing.ty {
            return Err(Misfit::OtherType {
                address: address.clone(),
                held: held.to_owned(),
                given: thing.ty.clone(),
            });
        }
        let fields = self.fields_now_of(id);
        if let Some(name) = first_other_field(&fields, &thing.fields) {
            return Err(Misfit::OtherValue(Box::new(OtherValue {
                address: address.clone(),
                held: value_in(&fields, &name),
                given: value_in(&thing.fields, &name),
                field: name,
            })));
        }
        for (name, _) in &fields {
            self.set_field(id, (name, None));
        }
        if self.life(id).is_some_and(|life| life.references_to_it > 0) {
            return Err(Misfit::StillReferredTo {
                address: address.clone(),
                by: self.first_that_refers_to(id),
            });
        }
        self.leave(address);
        self.set_address(id, None);
        Ok(())
    }

    fn first_that_refers_to(&self, id: usize) -> Option<Address> {
        let refers = |life: &&Life| {
            let mut values = life.fields.iter().filter_map(|(_, values)| values.now());
            values.any(|value| *value == Value::Thing(id))
        };
        let other = self.list.iter().find(refers)?;
        other.addresses.now().cloned()
    }

    pub(crate) fn first_difference_from(&self, things: &[Thing]) -> Option<Address> {
        let given: HashMap<&Address, &Thing> =
            things.iter().map(|thing| (&thing.address, thing)).collect();
        let of_the_lives = self.list.iter().enumerate().filter_map(|(id, life)| {
            let address = life.addresses.now()?;
            let is_the_same = given.get(address).is_some_and(|thing| {
                thing.ty == life.ty
                    && first_other_field(&self.fields_now_of(id), &thing.fields).is_none()
            });
            (!is_the_same).then_some(address)
        });
        let of_the_things = given
            .keys()
            .copied()
            .filter(|address| self.id_now_at(address).is_none());
        of_the_lives.chain(of_the_things).min().cloned()
    }
}

fn first_other_field(
    one: &[(String, FieldOfAThing)],
    other: &[(String, FieldOfAThing)],
) -> Option<String> {
    one.iter()
        .chain(other)
        .map(|(name, _)| name)
        .find(|name| value_in(one, name) != value_in(other, name))
        .cloned()
}
