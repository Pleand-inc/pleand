use std::ffi::OsString;
use std::fmt;
use std::io::{self, ErrorKind};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use postgres::{Client, Config};
use rustls::RootCertStore;

use crate::store::Store;
use crate::tls::{connector, fault_of};

const TIME_TO_CONNECT: Duration = Duration::from_secs(10);

const MODES_THAT_ASK_FOR_A_VALID_CERTIFICATE: [&str; 2] =
    ["sslmode=verify-full", "sslmode=verify-ca"];

const MODE_THAT_ASKS_FOR_TLS: &str = "sslmode=require";

#[derive(Debug)]
enum Fault {
    NoVariable,
    Empty,
    NotRead,
    Silent(Duration),
    NoAnswer(io::Error),
    Certificate(&'static str),
    Tls,
    Refused(String),
    OfTheDriver(String),
}

#[derive(Debug)]
pub struct NoConnection {
    variable: String,
    fault: Fault,
}

pub struct AddressOfTheRecords {
    variable: String,
    config: Config,
    time: Duration,
}

fn with_the_modes_of_the_driver(address: &str) -> String {
    let (before, parameters) = match address.split_once("://") {
        Some(_) => address.split_at(address.find('?').unwrap_or(address.len())),
        None => ("", address),
    };
    let parameters = MODES_THAT_ASK_FOR_A_VALID_CERTIFICATE
        .iter()
        .fold(parameters.to_owned(), |text, mode| {
            text.replace(mode, MODE_THAT_ASKS_FOR_TLS)
        });
    format!("{before}{parameters}")
}

impl Fault {
    fn of(error: postgres::Error) -> Self {
        if let Some(code) = error.code() {
            return Self::Refused(code.code().to_owned());
        }
        let Some(source) = error.into_source() else {
            return Self::OfTheDriver(String::from("the driver gives no reason"));
        };
        match source.downcast::<io::Error>() {
            Ok(failure) => Self::of_the_connection(*failure),
            Err(source) => Self::OfTheDriver(source.to_string()),
        }
    }

    fn of_the_connection(failure: io::Error) -> Self {
        match failure.downcast::<rustls::Error>() {
            Ok(rustls::Error::InvalidCertificate(fault)) => Self::Certificate(fault_of(&fault)),
            Ok(_) => Self::Tls,
            Err(failure) => Self::NoAnswer(failure),
        }
    }
}

impl AddressOfTheRecords {
    pub fn read(variable: &str, value: Option<OsString>) -> Result<Self, NoConnection> {
        let without = |fault| NoConnection {
            variable: variable.to_owned(),
            fault,
        };
        let value = value.ok_or_else(|| without(Fault::NoVariable))?;
        if value.is_empty() {
            return Err(without(Fault::Empty));
        }
        let address = value.into_string().map_err(|_| without(Fault::NotRead))?;
        let mut config: Config = with_the_modes_of_the_driver(&address)
            .parse()
            .map_err(|_| without(Fault::NotRead))?;
        if config.get_hosts().is_empty() && config.get_hostaddrs().is_empty() {
            return Err(without(Fault::NotRead));
        }
        let time = config
            .get_connect_timeout()
            .copied()
            .unwrap_or(TIME_TO_CONNECT);
        config.connect_timeout(time);
        Ok(Self {
            variable: variable.to_owned(),
            config,
            time,
        })
    }

    pub fn connected(self, authorities: RootCertStore) -> Result<Store, NoConnection> {
        let Self {
            variable,
            config,
            time,
        } = self;
        match connected_within(config, time, authorities) {
            Ok(client) => Ok(Store::of(client)),
            Err(fault) => Err(NoConnection { variable, fault }),
        }
    }
}

fn connected_within(
    config: Config,
    time: Duration,
    authorities: RootCertStore,
) -> Result<Client, Fault> {
    let connector = connector(authorities).map_err(|_| Fault::Tls)?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let is_waited_for = sender.send(config.connect(connector)).is_ok();
        drop(sender);
        is_waited_for
    });
    match receiver.recv_timeout(time) {
        Ok(connected) => connected.map_err(|error| match Fault::of(error) {
            Fault::NoAnswer(failure) if failure.kind() == ErrorKind::TimedOut => {
                Fault::Silent(time)
            }
            fault => fault,
        }),
        Err(_) => Err(Fault::Silent(time)),
    }
}

fn seconds(time: Duration) -> String {
    match time.as_secs() {
        1 => String::from("1 second"),
        count => format!("{count} seconds"),
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoVariable => formatter.write_str("which is not there"),
            Self::Empty => formatter.write_str("which is empty"),
            Self::NotRead => formatter
                .write_str("whose text cannot be read as the address of a PostgreSQL database"),
            Self::Silent(time) => write!(
                formatter,
                "and the database there did not answer in {}",
                seconds(*time)
            ),
            Self::NoAnswer(failure) => {
                write!(formatter, "and no database answers there: {failure}")
            }
            Self::Certificate(fault) => write!(
                formatter,
                "and the certificate of the server there is not valid: {fault}"
            ),
            Self::Tls => formatter.write_str("and no connection with TLS could be made there"),
            Self::Refused(code) => write!(
                formatter,
                "and the database there refuses the connection with the code {code}"
            ),
            Self::OfTheDriver(reason) => {
                write!(formatter, "and no connection could be made there: {reason}")
            }
        }
    }
}

impl fmt::Display for NoConnection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the address of the records is to stand in the variable `{}`, {}",
            self.variable, self.fault
        )
    }
}
