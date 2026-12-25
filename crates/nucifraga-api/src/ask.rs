//! What `probe` asks of a service that runs (OPS-1.2).

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, Error, SignatureScheme};
use tokio::io::{
    self, AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader,
};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;

use crate::receive::REQUEST_ID;

/// It leaves time, of the 5 seconds that a check of health has, to begin and to end the program.
const LONGEST: Duration = Duration::from_secs(4);

/// How the service speaks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Encryption {
    /// With its certificate.
    Tls,
    /// Without one.
    None,
}

/// What the service said.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Asked {
    /// That it is ready.
    Ready,
    /// Something else: it is started and it is not ready.
    NotReady,
    /// Nothing in its time.
    Nothing,
}

/// Asks for `/readyz`, in less than 5 seconds. `name` is that of the service, with its port if it has one.
pub async fn ask(service: SocketAddr, name: &str, encryption: Encryption) -> Asked {
    let answered = timeout(LONGEST, head(service, name, encryption)).await;
    match answered
        .ok()
        .and_then(Result::ok)
        .as_deref()
        .and_then(state)
    {
        Some("200") => Asked::Ready,
        Some(_) => Asked::NotReady,
        None => Asked::Nothing,
    }
}

/// The state of an answer of Nucifraga. Another program that has its port does not put the number of the request.
fn state(head: &str) -> Option<&str> {
    let mut lines = head.split("\r\n");
    let state = lines.next()?.strip_prefix("HTTP/1.1 ")?.split(' ').next()?;
    let mut names = lines.filter_map(|line| line.split(':').next());
    names
        .any(|name| name.eq_ignore_ascii_case(REQUEST_ID.as_str()))
        .then_some(state)
}

/// What the heads of an answer may take: those of ours are far fewer.
const LARGEST_ANSWER: u64 = 8 * 1024;

async fn head(service: SocketAddr, name: &str, encryption: Encryption) -> io::Result<String> {
    let stream = TcpStream::connect(service).await?;
    if encryption == Encryption::None {
        return exchange(stream, name).await;
    }
    let settings = ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(io::Error::other)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(AnyCertificate))
        .with_no_client_auth();
    let host = name.rsplit_once(':').map_or(name, |(host, _)| host);
    let host = ServerName::try_from(host.to_owned());
    let host = host.unwrap_or_else(|_| ServerName::from(service.ip()));
    let connector = TlsConnector::from(Arc::new(settings));
    exchange(connector.connect(host, stream).await?, name).await
}

/// Asks, and gives the heads of the answer.
async fn exchange(stream: impl AsyncRead + AsyncWrite + Unpin, name: &str) -> io::Result<String> {
    let mut stream = BufReader::new(stream).take(LARGEST_ANSWER);
    let request = format!("GET /readyz HTTP/1.1\r\nHost: {name}\r\nConnection: close\r\n\r\n");
    stream.get_mut().write_all(request.as_bytes()).await?;
    stream.get_mut().flush().await?;
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        if stream.read_line(&mut head).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
    }
    Ok(head)
}

/// Admits whatever certificate there is, because it sends nothing and believes only the state and whose it is: it is the only exception to
/// THR-4.2.
#[derive(Debug)]
struct AnyCertificate;

impl ServerCertVerifier for AnyCertificate {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        let algorithms = default_provider().signature_verification_algorithms;
        algorithms.supported_schemes()
    }
}
