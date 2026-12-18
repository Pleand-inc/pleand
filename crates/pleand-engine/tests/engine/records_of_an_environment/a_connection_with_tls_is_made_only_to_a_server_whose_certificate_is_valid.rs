#![cfg(test)]

use pleand_engine::{AddressOfTheRecords, EnvironmentOfTheRecords, NoConnection, Store};
use rustls::RootCertStore;

use super::server_with_tls::{given_by_an_authority, signed_by_itself, Server, Way};
use crate::database::Database;
use crate::migrations::Migrations;
use crate::setting::{environment, VARIABLE};

const NOT_READ: &str = "cannot be read as the address of a PostgreSQL database";

fn connected(address: &str, authorities: &RootCertStore) -> Result<Store, NoConnection> {
    AddressOfTheRecords::read(VARIABLE, Some(address.into()))?.connected(authorities.clone())
}

fn assert_that_it_reads(store: Store) {
    let past = Migrations::of_the_example().past();
    let records = EnvironmentOfTheRecords::read(store, environment("develop"), past).unwrap();
    assert_eq!(records.plan().migrations.len(), 2);
}

fn assert_no_connection(connected: Result<Store, NoConnection>, reason: &str) {
    match connected {
        Ok(_) => panic!("there is a connection, and not: {reason}"),
        Err(failure) => {
            let message = failure.to_string();
            assert!(message.ends_with(reason), "{message}");
        }
    }
}

#[test]
fn a_server_whose_certificate_is_not_valid() {
    let database = Database::named("certificate");
    let (for_another_name, authorities) = given_by_an_authority("other.test");
    let servers = [
        (signed_by_itself(), "no known authority gave it"),
        (for_another_name, "it is for another name"),
    ];
    for (identity, reason) in servers {
        let server = Server::in_front_of(&database, Some(identity));
        for mode in [
            None,
            Some("prefer"),
            Some("require"),
            Some("verify-ca"),
            Some("verify-full"),
        ] {
            let address = server.address(&database, mode);
            assert_no_connection(
                connected(&address, &authorities),
                &format!("and the certificate of the server there is not valid: {reason}"),
            );
        }
    }
}

#[test]
fn a_server_without_tls() {
    let database = Database::named("without_tls");
    let server = Server::in_front_of(&database, None);
    let authorities = RootCertStore::empty();
    for mode in [None, Some("disable"), Some("prefer")] {
        let address = server.address(&database, mode);
        assert_that_it_reads(connected(&address, &authorities).unwrap());
        assert_eq!(server.way(), Way::WithoutTls);
    }
    for mode in ["require", "verify-ca", "verify-full"] {
        let address = server.address(&database, Some(mode));
        assert_no_connection(
            connected(&address, &authorities),
            "and no connection could be made there: server does not support TLS",
        );
    }
    let address = server.address(&database, Some("allow"));
    assert_no_connection(connected(&address, &authorities), NOT_READ);
}

#[test]
fn a_server_with_a_valid_certificate() {
    let database = Database::named("valid");
    let (identity, authorities) = given_by_an_authority("localhost");
    let server = Server::in_front_of(&database, Some(identity));
    for mode in [None, Some("prefer"), Some("require"), Some("verify-full")] {
        let address = server.address(&database, mode);
        assert_that_it_reads(connected(&address, &authorities).unwrap());
        assert_eq!(server.way(), Way::WithTls);
    }
}
