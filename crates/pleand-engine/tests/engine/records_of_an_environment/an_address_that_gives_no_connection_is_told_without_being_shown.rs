#![cfg(test)]

use std::ffi::OsString;
use std::net::TcpListener;
use std::time::{Duration, Instant};

use pleand_engine::{authorities_of_the_web, AddressOfTheRecords, NoConnection};

use crate::database::Database;

const VARIABLE: &str = "RECORDS";
const SECRETS: [&str; 5] = [
    "no address",
    "role_of_nobody",
    "word_of_nobody",
    "127.0.0.1",
    "database_of_nobody",
];

fn no_connection(value: Option<&str>) -> NoConnection {
    let value = value.map(OsString::from);
    let connected = AddressOfTheRecords::read(VARIABLE, value)
        .and_then(|address| address.connected(authorities_of_the_web()));
    match connected {
        Ok(_) => panic!("there is a connection"),
        Err(failure) => failure,
    }
}

fn told(value: Option<&str>) -> String {
    let message = no_connection(value).to_string();
    for secret in SECRETS {
        assert!(!message.contains(secret), "{message}");
    }
    let before = format!("the address of the records is to stand in the variable `{VARIABLE}`, ");
    message.strip_prefix(&before).unwrap().to_owned()
}

fn nobody_at(port: u16) -> String {
    format!("postgres://role_of_nobody:word_of_nobody@127.0.0.1:{port}/database_of_nobody")
}

#[test]
fn each_address_that_gives_no_connection() {
    assert_eq!(told(None), "which is not there");
    assert_eq!(told(Some("")), "which is empty");
    let with_a_wrong_scheme = nobody_at(5432).replace("postgres:", "postgre:") + "?sslmode=require";
    for not_read in ["no address", &with_a_wrong_scheme] {
        assert_eq!(
            told(Some(not_read)),
            "whose text cannot be read as the address of a PostgreSQL database"
        );
    }

    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    assert!(told(Some(&nobody_at(port))).starts_with("and no database answers there: "));

    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = silent.local_addr().unwrap().port();
    let begun = Instant::now();
    assert_eq!(
        told(Some(&format!("{}?connect_timeout=1", nobody_at(port)))),
        "and the database there did not answer in 1 second"
    );
    assert!((Duration::from_secs(1)..Duration::from_secs(5)).contains(&begun.elapsed()));

    let database = Database::named("no_connection");
    let (user, password) = database.user();
    let address = database.address_for((&user, &password));
    let without_its_database = address.replace(&database.name, "database_of_nobody");
    assert_eq!(
        told(Some(&without_its_database)),
        "and the database there refuses the connection with the code 3D000"
    );
    assert_eq!(
        told(Some(
            &database.address_for(("role_of_nobody", "word_of_nobody"))
        )),
        "and the database there refuses the connection with the code 28P01"
    );
}
