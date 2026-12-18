#![cfg(test)]

use std::env;
use std::process::{self, Command, Output};
use std::thread;
use std::time::{Duration, Instant};

use postgres::config::Host;
use postgres::{Client, Config, NoTls};

const ADDRESS_FROM_A_PERSON: &str = "PLEAND_TEST_DATABASE";
const CONTAINER: &str = "pleand-tests";
const IMAGE: &str = "postgres:18-alpine";
const PASSWORD: &str = "of-the-tests";
const TIME_TO_START: Duration = Duration::from_secs(90);
const TIME_BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(100);

const TABLES: [(&str, &str); 5] = [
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
    ("request", "made_in, made_at, address, kind, after"),
];

pub struct Database {
    server: Config,
    name: String,
}

fn docker(arguments: &[&str]) -> Output {
    Command::new("docker")
        .args(arguments)
        .output()
        .unwrap_or_else(|failure| {
            panic!(
                "the tests need a PostgreSQL: start Docker, or give the address of one in {ADDRESS_FROM_A_PERSON} ({failure})"
            )
        })
}

fn port_of_the_container() -> Option<u16> {
    let shown = docker(&["port", CONTAINER, "5432/tcp"]);
    let shown = String::from_utf8(shown.stdout).unwrap();
    shown.lines().next()?.rsplit(':').next()?.parse().ok()
}

fn start_the_container() -> Output {
    let password = format!("POSTGRES_PASSWORD={PASSWORD}");
    let started = docker(&[
        "run",
        "--detach",
        "--name",
        CONTAINER,
        "--env",
        &password,
        "--tmpfs",
        "/var/lib/postgresql",
        "--publish",
        "127.0.0.1::5432",
        IMAGE,
        "-c",
        "fsync=off",
        "-c",
        "max_connections=500",
    ]);
    docker(&["start", CONTAINER]);
    started
}

fn server_in_the_container() -> Config {
    let port = port_of_the_container().unwrap_or_else(|| {
        let begun = Instant::now();
        let started = start_the_container();
        loop {
            if let Some(port) = port_of_the_container() {
                return port;
            }
            assert!(
                begun.elapsed() < TIME_TO_START,
                "the tests need a PostgreSQL: start Docker, or give the address of one in {ADDRESS_FROM_A_PERSON} ({})",
                String::from_utf8_lossy(&started.stderr)
            );
            thread::sleep(TIME_BETWEEN_TWO_LOOKS);
        }
    });
    let mut config = Config::new();
    config
        .host("127.0.0.1")
        .port(port)
        .user("postgres")
        .password(PASSWORD)
        .dbname("postgres");
    config
}

fn server() -> Config {
    match env::var(ADDRESS_FROM_A_PERSON) {
        Ok(address) => address.parse().unwrap(),
        Err(_) => server_in_the_container(),
    }
}

fn connected(config: &Config) -> Client {
    let begun = Instant::now();
    loop {
        match config.connect(NoTls) {
            Ok(client) => return client,
            Err(failure) => assert!(begun.elapsed() < TIME_TO_START, "{failure:?}"),
        }
        thread::sleep(TIME_BETWEEN_TWO_LOOKS);
    }
}

pub fn statements_that_let_time_pass(time: Duration) -> String {
    let time = format!("interval '{} microseconds'", time.as_micros());
    format!(
        "update pleand.environment set written_at = written_at - {time};
         update pleand.request set written_at = written_at - {time}"
    )
}

impl Database {
    pub fn named(name: &str) -> Self {
        let database = Self {
            server: server(),
            name: format!("pleand_{}_{name}", process::id()),
        };
        database.on_the_server(&format!("create database \"{}\"", database.name));
        database
    }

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

    fn on_the_server(&self, statement: &str) {
        connected(&self.server).batch_execute(statement).unwrap();
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn host(&self) -> String {
        match self.server.get_hosts().first() {
            Some(Host::Tcp(host)) => host.clone(),
            Some(Host::Unix(_)) | None => panic!("{ADDRESS_FROM_A_PERSON} has to name a host"),
        }
    }

    pub fn port(&self) -> u16 {
        self.server.get_ports().first().copied().unwrap_or(5432)
    }

    pub fn user(&self) -> (String, String) {
        let user = self.server.get_user().unwrap();
        let password = self.server.get_password().unwrap_or_default();
        (
            user.to_owned(),
            String::from_utf8(password.to_vec()).unwrap(),
        )
    }

    pub fn address_for(&self, (user, password): (&str, &str)) -> String {
        let (host, port) = (self.host(), self.port());
        format!("postgres://{user}:{password}@{host}:{port}/{}", self.name)
    }

    pub fn address(&self) -> String {
        let (user, password) = self.user();
        self.address_for((&user, &password))
    }

    pub fn client(&self) -> Client {
        connected(self.server.clone().dbname(&self.name))
    }

    pub fn execute(&self, statements: &str) {
        self.client().batch_execute(statements).unwrap();
    }

    pub fn column(&self, query: &str) -> Vec<String> {
        let rows = self.client().query(query, &[]).unwrap();
        rows.iter().map(|row| row.get(0)).collect()
    }

    pub fn one(&self, query: &str) -> String {
        let mut column = self.column(query);
        assert_eq!(column.len(), 1, "{query} gave {column:?}");
        column.remove(0)
    }

    pub fn has_the_schema(&self) -> bool {
        self.one("select (to_regnamespace('pleand') is not null)::text") == "true"
    }

    pub fn every_row(&self) -> Vec<String> {
        self.rows_of(|table, _| format!("select * from pleand.{table}"))
    }

    pub fn rows_without_their_times(&self) -> Vec<String> {
        self.rows_of(|table, columns| format!("select {columns} from pleand.{table}"))
    }

    fn rows_of(&self, query: fn(&str, &str) -> String) -> Vec<String> {
        if !self.has_the_schema() {
            return Vec::new();
        }
        let query = TABLES.map(|(table, columns)| {
            let rows = query(table, columns);
            format!("select '{table} ' || row_to_json(t)::text from ({rows}) t")
        });
        self.column(&format!("{} order by 1", query.join(" union all ")))
    }

    pub fn let_time_pass(&self, time: Duration) {
        self.execute(&statements_that_let_time_pass(time));
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        self.on_the_server(&format!(
            "drop database if exists \"{}\" with (force)",
            self.name
        ));
    }
}
