use rustls::crypto::aws_lc_rs;
use rustls::{CertificateError, ClientConfig, Error, RootCertStore};
use tokio_postgres_rustls::MakeRustlsConnect;

#[must_use]
pub fn authorities_of_the_web() -> RootCertStore {
    RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned())
}

pub(crate) fn connector(authorities: RootCertStore) -> Result<MakeRustlsConnect, Error> {
    let config = ClientConfig::builder_with_provider(aws_lc_rs::default_provider().into())
        .with_safe_default_protocol_versions()?
        .with_root_certificates(authorities)
        .with_no_client_auth();
    Ok(MakeRustlsConnect::new(config))
}

pub(crate) fn fault_of(certificate: &CertificateError) -> &'static str {
    if matches!(
        certificate,
        CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. }
    ) {
        "it is for another name"
    } else if matches!(certificate, CertificateError::UnknownIssuer) {
        "no known authority gave it"
    } else if matches!(
        certificate,
        CertificateError::Expired | CertificateError::ExpiredContext { .. }
    ) {
        "it is over"
    } else {
        "it cannot be checked"
    }
}
