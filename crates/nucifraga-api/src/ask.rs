//! What `probe` asks of a service that runs (OPS-1.2).

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, Error, SignatureScheme};
use tokio::io::{self, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;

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
    match timeout(LONGEST, state(service, name, encryption)).await {
        Ok(Ok(state)) if state == READY => Asked::Ready,
        Ok(Ok(state)) if state.starts_with(b"HTTP/1.1 ") => Asked::NotReady,
        _ => Asked::Nothing,
    }
}

const READY: [u8; 12] = *b"HTTP/1.1 200";

async fn state(service: SocketAddr, name: &str, encryption: Encryption) -> io::Result<[u8; 12]> {
    let stream = TcpStream::connect(service).await?;
    if encryption == Encryption::None {
        return first_line(stream, name).await;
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
    first_line(connector.connect(host, stream).await?, name).await
}

/// The beginning of the answer: nothing else of it is believed, nor read.
async fn first_line(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    name: &str,
) -> io::Result<[u8; 12]> {
    let request = format!("GET /readyz HTTP/1.1\r\nHost: {name}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await?;
    stream.flush().await?;
    let mut state = [0; 12];
    stream.read_exact(&mut state).await?;
    Ok(state)
}

/// Admits whatever certificate there is, because it sends nothing and believes only the state: it is the only exception to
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
