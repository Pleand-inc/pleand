#![cfg(test)]

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use pleand_engine::{Answer, Assigned, Body, Part, Request, Value};

const NUMBER: &str = "number";
const FIRST_NUMBER: i64 = 28;
const MOST_BETWEEN_TWO_CLOCKS: Duration = Duration::from_secs(60);
const A_LONG_TIME: Duration = Duration::from_secs(7 * 24 * 60 * 60);

pub type Fields = BTreeMap<String, Value>;

#[derive(Debug, Clone)]
struct Held {
    ty: String,
    fields: Fields,
    made_at: SystemTime,
}

#[derive(Debug, Clone)]
pub struct Service {
    things: BTreeMap<i64, Held>,
    next_number: i64,
    received: Vec<Request>,
    looks: usize,
}

pub fn in_short(request: &Request) -> String {
    format!("{} {}", request.kind(), request.address)
}

pub fn numbered(number: i64) -> Assigned {
    Assigned([(NUMBER.to_owned(), Part::Int(number))].into())
}

pub fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

fn number_of(assigned: &Assigned) -> i64 {
    match assigned.0.get(NUMBER) {
        Some(Part::Int(number)) => *number,
        Some(Part::Text(_)) | None => panic!("{assigned:?} holds no number"),
    }
}

fn number_referred_to(value: &Value) -> Option<i64> {
    match value {
        Value::Thing(assigned) => Some(number_of(assigned)),
        Value::Text(_) | Value::Int(_) | Value::Secret(_) => None,
    }
}

fn with_names(fields: &[(String, Value)]) -> Fields {
    fields.iter().cloned().collect()
}

fn fields_of_a_making(request: &Request) -> Fields {
    match &request.body {
        Body::Create { fields } => with_names(fields),
        Body::Update { .. } | Body::Delete { .. } => panic!("{request:?} makes nothing"),
    }
}

impl Service {
    pub fn empty() -> Self {
        Self {
            things: BTreeMap::new(),
            next_number: FIRST_NUMBER,
            received: Vec::new(),
            looks: 0,
        }
    }

    pub fn gives_next(&mut self, number: i64) {
        self.next_number = number;
    }

    fn put(&mut self, held: Held) -> i64 {
        let number = self.next_number;
        self.next_number += 1;
        self.things.insert(number, held);
        number
    }

    pub fn has_had_for_long(&mut self, request: &Request) -> i64 {
        self.put(Held {
            ty: request.ty.clone(),
            fields: fields_of_a_making(request),
            made_at: SystemTime::now() - A_LONG_TIME,
        })
    }

    pub fn carry_out(&mut self, request: &Request) -> Answer {
        self.received.push(request.clone());
        match &request.body {
            Body::Create { fields } => self.make(&request.ty, with_names(fields)),
            Body::Update { thing, fields } => self.change(number_of(thing), with_names(fields)),
            Body::Delete { thing } => self.delete(number_of(thing)),
        }
    }

    fn has_each_thing_of(&self, fields: &Fields) -> bool {
        let mut numbers = fields.values().filter_map(number_referred_to);
        numbers.all(|number| self.things.contains_key(&number))
    }

    fn make(&mut self, ty: &str, fields: Fields) -> Answer {
        if !self.has_each_thing_of(&fields) {
            return Answer::Refused("a thing that is referred to is not there".to_owned());
        }
        let number = self.put(Held {
            ty: ty.to_owned(),
            fields,
            made_at: SystemTime::now(),
        });
        Answer::CarriedOut(numbered(number))
    }

    fn change(&mut self, number: i64, fields: Fields) -> Answer {
        if !self.has_each_thing_of(&fields) {
            return Answer::Refused("a thing that is referred to is not there".to_owned());
        }
        match self.things.get_mut(&number) {
            Some(held) => {
                held.fields.extend(fields);
                Answer::CarriedOut(Assigned::default())
            }
            None => Answer::NotThere,
        }
    }

    fn delete(&mut self, number: i64) -> Answer {
        let mut fields = self.things.values().flat_map(|held| held.fields.values());
        if fields.any(|value| number_referred_to(value) == Some(number)) {
            return Answer::Refused("another thing refers to it".to_owned());
        }
        match self.things.remove(&number) {
            Some(_) => Answer::CarriedOut(Assigned::default()),
            None => Answer::NotThere,
        }
    }

    pub fn look(&mut self, request: &Request, since: SystemTime) -> Vec<Assigned> {
        self.looks += 1;
        let wanted = fields_of_a_making(request);
        self.things
            .iter()
            .filter(|(_, held)| held.ty == request.ty && held.fields == wanted)
            .filter(|(_, held)| held.made_at + MOST_BETWEEN_TWO_CLOCKS >= since)
            .map(|(number, _)| numbered(*number))
            .collect()
    }

    pub fn looks(&self) -> usize {
        self.looks
    }

    pub fn received(&self) -> &[Request] {
        &self.received
    }

    pub fn received_in_short(&self) -> Vec<String> {
        self.received.iter().map(in_short).collect()
    }

    pub fn forget_what_was_received(&mut self) {
        self.received.clear();
        self.looks = 0;
    }

    pub fn fields_of_each(&self, ty: &str) -> Vec<Fields> {
        let held = self.things.values().filter(|held| held.ty == ty);
        held.map(|held| held.fields.clone()).collect()
    }

    pub fn shown(&self) -> Vec<String> {
        let things = self.things.iter();
        things
            .map(|(number, held)| format!("{number} {} {:?}", held.ty, held.fields))
            .collect()
    }
}
