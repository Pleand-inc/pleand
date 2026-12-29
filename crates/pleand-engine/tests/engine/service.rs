#![cfg(test)]

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use pleand_engine::{
    Answer, AnswerOfAReading, Assigned, Body, Found, Part, Request, ThingOfTheService, Value,
    WhatToRead,
};

const NUMBER: &str = "number";
const FIELD_OF_A_SECRET: &str = "key";
const FIRST_NUMBER: i64 = 28;
const MOST_BETWEEN_TWO_CLOCKS: Duration = Duration::from_mins(1);
const A_LONG_TIME: Duration = Duration::from_hours(7 * 24);

pub type Fields = BTreeMap<String, Value>;

#[derive(Debug, Clone)]
struct Held {
    ty: String,
    fields: Fields,
    made_with: Fields,
    made_at: SystemTime,
}

#[derive(Debug, Clone)]
pub struct Service {
    things: BTreeMap<i64, Held>,
    acts: Vec<String>,
    next_number: i64,
    received: Vec<Request>,
    looks: usize,
}

pub fn in_short(request: &Request) -> String {
    format!("{} {}", request.kind(), request.address)
}

fn reading_in_short(what: &WhatToRead) -> String {
    let things = what.things.iter().map(|thing| {
        let whole = thing.wants_the_whole.then_some("whole");
        let fields = thing.fields.iter().map(String::as_str);
        let parts: Vec<&str> = whole.into_iter().chain(fields).collect();
        format!(
            "{} {}({})",
            thing.address,
            number_of(&thing.assigned),
            parts.join(" ")
        )
    });
    things.collect::<Vec<_>>().join(", ")
}

fn found_in(value: Option<&Value>) -> Found {
    match value {
        None => Found::Empty,
        Some(Value::Text(text)) => Found::Text(text.clone()),
        Some(Value::Int(number)) => Found::Int(*number),
        Some(Value::Bool(value)) => Found::Bool(*value),
        Some(Value::Thing(assigned)) => Found::Thing(assigned.clone()),
        Some(Value::Secret(name)) => panic!("the secret {name} was asked for"),
    }
}

fn whole_of(fields: &Fields) -> String {
    let shown = fields.iter().filter(|(name, _)| *name != FIELD_OF_A_SECRET);
    let shown = shown.map(|(name, value)| {
        let written = match value {
            Value::Text(text) => format!("\"{text}\""),
            Value::Int(number) => number.to_string(),
            Value::Bool(value) => value.to_string(),
            Value::Thing(assigned) => number_of(assigned).to_string(),
            Value::Secret(name) => panic!("the secret {name} is shown"),
        };
        format!("\"{name}\": {written}")
    });
    format!("{{{}}}", shown.collect::<Vec<_>>().join(", "))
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
        Value::Text(_) | Value::Int(_) | Value::Bool(_) | Value::Secret(_) => None,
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
            acts: Vec::new(),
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
            made_with: fields_of_a_making(request),
            made_at: SystemTime::now() - A_LONG_TIME,
        })
    }

    pub fn carry_out(&mut self, request: &Request) -> Answer {
        self.acts.push(in_short(request));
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
            made_with: fields.clone(),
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
            .filter(|(_, held)| held.ty == request.ty && held.made_with == wanted)
            .filter(|(_, held)| held.made_at + MOST_BETWEEN_TWO_CLOCKS >= since)
            .map(|(number, _)| numbered(*number))
            .collect()
    }

    pub fn gets_of_a_person(&mut self, ty: &str, fields: &[(&str, Value)]) -> i64 {
        let fields = fields.iter();
        let fields: Fields = fields
            .map(|(name, value)| ((*name).to_owned(), value.clone()))
            .collect();
        self.put(Held {
            ty: ty.to_owned(),
            made_with: fields.clone(),
            fields,
            made_at: SystemTime::now(),
        })
    }

    pub fn is_changed_by_a_person(&mut self, number: i64, (field, value): (&str, Value)) {
        let held = self.things.get_mut(&number).unwrap();
        held.fields.insert(field.to_owned(), value);
    }

    pub fn numbers_of(&self, ty: &str) -> Vec<i64> {
        let held = self.things.iter().filter(|(_, held)| held.ty == ty);
        held.map(|(number, _)| *number).collect()
    }

    pub fn loses(&mut self, number: i64) {
        self.things.remove(&number).unwrap();
    }

    pub fn read(&mut self, what: &WhatToRead) -> AnswerOfAReading {
        self.acts.push(format!("read {}", reading_in_short(what)));
        let things = what.things.iter().map(|asked| {
            let held = self.things.get(&number_of(&asked.assigned))?;
            assert_eq!(held.ty, what.ty);
            let found = |name: &String| (name.clone(), found_in(held.fields.get(name)));
            Some(ThingOfTheService {
                fields: asked.fields.iter().map(found).collect(),
                whole: asked.wants_the_whole.then(|| whole_of(&held.fields)),
            })
        });
        AnswerOfAReading::Things(things.collect())
    }

    pub fn acts(&self) -> &[String] {
        &self.acts
    }

    pub fn looks(&self) -> usize {
        self.looks
    }

    pub fn received(&self) -> &[Request] {
        &self.received
    }

    pub fn changes_of(&self, field: &str) -> Vec<Value> {
        let changes = self.received.iter().filter_map(|request| {
            let Body::Update { fields, .. } = &request.body else {
                return None;
            };
            with_names(fields).remove(field)
        });
        changes.collect()
    }

    pub fn received_in_short(&self) -> Vec<String> {
        self.received.iter().map(in_short).collect()
    }

    pub fn forget_what_was_received(&mut self) {
        self.received.clear();
        self.acts.clear();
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
