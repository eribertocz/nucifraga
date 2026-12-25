//! With what the door proves who it is, and how it encrypts (THR-4.2).

use std::fmt;
use std::sync::Arc;

use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::server::ParsedCertificate;
use rustls::version::{TLS12, TLS13};
use rustls::{CertificateError, Error, ServerConfig};
use tokio_rustls::TlsAcceptor;

/// A certificate with its key, ready to be used.
#[derive(Clone)]
pub struct Certificate(pub(crate) TlsAcceptor);

/// Which of the two does not serve.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CertificateFault {
    /// The certificate.
    Certificate,
    /// The key, or it is not that of the certificate.
    Key,
}

impl Certificate {
    /// Reads both files, in PEM: the certificate goes first, and then those that lead to its authority. Its dates and its
    /// names are not looked at: that is of whoever connects.
    ///
    /// # Errors
    ///
    /// One of the two does not serve.
    pub fn of_pem(certificates: &[u8], key: &[u8]) -> Result<Self, CertificateFault> {
        let certificates: Vec<_> = CertificateDer::pem_slice_iter(certificates)
            .collect::<Result<_, _>>()
            .map_err(|_| CertificateFault::Certificate)?;
        let key = PrivateKeyDer::from_pem_slice(key).map_err(|_| CertificateFault::Key)?;
        if certificates.is_empty() || certificates.iter().any(is_broken) {
            return Err(CertificateFault::Certificate);
        }
        // The suites of the library are all modern: those of TLS 1.2 have forward secrecy and authenticated encryption.
        let settings = ServerConfig::builder_with_provider(Arc::new(default_provider()))
            .with_protocol_versions(&[&TLS13, &TLS12])
            .map(|settings| settings.with_no_client_auth());
        let settings = settings.and_then(|settings| settings.with_single_cert(certificates, key));
        let mut settings = settings.map_err(|refused| match refused {
            Error::InvalidCertificate(_) => CertificateFault::Certificate,
            _ => CertificateFault::Key,
        })?;
        settings.alpn_protocols = vec![b"http/1.1".to_vec()];
        Ok(Self(TlsAcceptor::from(Arc::new(settings))))
    }
}

/// The library looks only at the first one, and whoever connects would refuse the others. One of an old form that the library
/// does not use, as that of some authorities, is not broken.
fn is_broken(certificate: &CertificateDer<'_>) -> bool {
    let read = ParsedCertificate::try_from(certificate);
    matches!(
        read,
        Err(Error::InvalidCertificate(CertificateError::BadEncoding))
    )
}

/// It holds a key, so it is not printed (ENG-1.13).
impl fmt::Debug for Certificate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a certificate with its key")
    }
}
