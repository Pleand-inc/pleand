use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, DnType, IsCa, KeyPair};
use rustls::crypto::aws_lc_rs;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{RootCertStore, ServerConfig, ServerConnection, StreamOwned};

use crate::database::Database;

const REQUEST_FOR_TLS: [u8; 8] = [0, 0, 0, 8, 4, 210, 22, 47];
const MOMENT: Duration = Duration::from_millis(1);

pub struct Identity {
    certificate: CertificateDer<'static>,
    key: PrivateKeyDer<'static>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Way {
    WithTls,
    WithoutTls,
}

pub struct Server {
    port: u16,
    ways: Receiver<Way>,
}

pub fn signed_by_itself() -> Identity {
    let key = KeyPair::generate().unwrap();
    let parameters = CertificateParams::new(vec!["localhost".to_owned()]).unwrap();
    Identity {
        certificate: parameters.self_signed(&key).unwrap().into(),
        key: PrivateKeyDer::try_from(key.serialize_der()).unwrap(),
    }
}

pub fn given_by_an_authority(name: &str) -> (Identity, RootCertStore) {
    let mut parameters = CertificateParams::new(Vec::new()).unwrap();
    parameters.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    parameters
        .distinguished_name
        .push(DnType::CommonName, "authority of the tests");
    let authority = CertifiedIssuer::self_signed(parameters, KeyPair::generate().unwrap()).unwrap();
    let key = KeyPair::generate().unwrap();
    let parameters = CertificateParams::new(vec![name.to_owned()]).unwrap();
    let mut authorities = RootCertStore::empty();
    authorities.add(authority.der().clone()).unwrap();
    let identity = Identity {
        certificate: parameters.signed_by(&key, &authority).unwrap().into(),
        key: PrivateKeyDer::try_from(key.serialize_der()).unwrap(),
    };
    (identity, authorities)
}

fn configuration(identity: Identity) -> ServerConfig {
    ServerConfig::builder_with_provider(aws_lc_rs::default_provider().into())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![identity.certificate], identity.key)
        .unwrap()
}

fn pass(from: &mut impl Read, to: &mut impl Write) -> bool {
    let mut bytes = [0; 4096];
    match from.read(&mut bytes) {
        Ok(0) => false,
        Ok(count) => to.write_all(&bytes[..count]).is_ok() && to.flush().is_ok(),
        Err(failure) => matches!(failure.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut),
    }
}

fn pass_both_ways(mut client: impl Read + Write, mut database: TcpStream) {
    database.set_read_timeout(Some(MOMENT)).unwrap();
    while pass(&mut client, &mut database) && pass(&mut database, &mut client) {}
}

fn serve(mut client: TcpStream, (database, tls): (&str, Option<ServerConfig>), ways: &Sender<Way>) {
    client.set_nodelay(true).unwrap();
    let mut first = [0; 8];
    if client.read_exact(&mut first).is_err() {
        return;
    }
    let mut database = TcpStream::connect(database).unwrap();
    database.set_nodelay(true).unwrap();
    if first != REQUEST_FOR_TLS {
        database.write_all(&first).unwrap();
    } else if let Some(tls) = tls {
        client.write_all(b"S").unwrap();
        let mut connection = ServerConnection::new(tls.into()).unwrap();
        if connection.complete_io(&mut client).is_err() {
            return;
        }
        client.set_read_timeout(Some(MOMENT)).unwrap();
        ways.send(Way::WithTls).unwrap();
        return pass_both_ways(StreamOwned::new(connection, client), database);
    } else {
        client.write_all(b"N").unwrap();
    }
    client.set_read_timeout(Some(MOMENT)).unwrap();
    ways.send(Way::WithoutTls).unwrap();
    pass_both_ways(client, database);
}

impl Server {
    pub fn in_front_of(database: &Database, identity: Option<Identity>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let database = format!("{}:{}", database.host(), database.port());
        let tls = identity.map(configuration);
        let (sender, ways) = mpsc::channel();
        thread::spawn(move || {
            for client in listener.incoming() {
                let (database, tls, sender) = (database.clone(), tls.clone(), sender.clone());
                thread::spawn(move || serve(client.unwrap(), (&database, tls), &sender));
            }
        });
        Self { port, ways }
    }

    pub fn address(&self, database: &Database, mode: Option<&str>) -> String {
        let (user, password) = database.user();
        let mode = mode.map_or_else(String::new, |mode| format!("?sslmode={mode}"));
        format!(
            "postgres://{user}:{password}@localhost:{}/{}{mode}",
            self.port,
            database.name()
        )
    }

    pub fn way(&self) -> Way {
        self.ways.recv().unwrap()
    }
}
