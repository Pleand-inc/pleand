#![cfg(test)]

use std::time::Duration;

use crate::database::Database;

const COLUMNS_WITHOUT_A_TIME: [(&str, &str); 6] = [
    ("environment", "name, form, has_ended"),
    ("targets", "name, provider, type, fields"),
    (
        "migrations",
        "name, place, hash, carried_out_at is not null as is_carried_out",
    ),
    (
        "things",
        "made_in, made_at, address, provider, type, fields, assigned, after, is_there",
    ),
    ("request", "made_in, made_at, address, kind, after, there"),
    (
        "kept",
        "made_in, made_at, address, field, value, is_secret, is_of_the_tool, migration",
    ),
];

pub fn statements_that_let_time_pass(time: Duration) -> String {
    let time = format!("interval '{} microseconds'", time.as_micros());
    format!(
        "update pleand.environment set written_at = written_at - {time};
         update pleand.request set written_at = written_at - {time}"
    )
}

impl Database {
    pub fn copy(&self, name: &str) -> Self {
        let copy = Self {
            server: self.server.clone(),
            name: format!("{}_{name}", self.name),
        };
        copy.on_the_server(&format!(
            "create database \"{}\" template \"{}\"",
            copy.name, self.name
        ));
        copy
    }

    pub fn rows_without_their_times(&self) -> Vec<String> {
        self.rows_of(&COLUMNS_WITHOUT_A_TIME)
    }

    pub fn let_time_pass(&self, time: Duration) {
        self.execute(&statements_that_let_time_pass(time));
    }
}
