//! The encryption (THR-4.2).

use std::sync::Arc;
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, DigitallySignedStruct, Error, ProtocolVersion, SignatureScheme,
    SupportedProtocolVersion,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

use super::invented::{Answer, Client, certificate, door, get};
use crate::doubles::InventedCertificate;
use crate::{Certificate, CertificateFault, Door, Phase};

/// Whoever connects trusts whoever holds the key, and looks at the signature.
#[derive(Debug)]
struct Signed;

impl ServerCertVerifier for Signed {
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
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = default_provider().signature_verification_algorithms;
        verify_tls12_signature(message, certificate, signature, &known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = default_provider().signature_verification_algorithms;
        verify_tls13_signature(message, certificate, signature, &known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        let known = default_provider().signature_verification_algorithms;
        known.supported_schemes()
    }
}

async fn agree(
    stream: DuplexStream,
    version: &'static SupportedProtocolVersion,
    protocols: &[&[u8]],
) -> std::io::Result<TlsStream<DuplexStream>> {
    let mut settings = ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_protocol_versions(&[version])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Signed))
        .with_no_client_auth();
    settings.alpn_protocols = protocols.iter().map(|one| one.to_vec()).collect();
    let name = ServerName::try_from("localhost").unwrap();
    TlsConnector::from(Arc::new(settings))
        .connect(name, stream)
        .await
}

/// A door that encrypts, and who may change its certificate.
fn encrypted() -> (Door, watch::Sender<Certificate>) {
    let (sender, receiver) = watch::channel(certificate(1));
    let door = Door {
        certificate: Some(receiver),
        ..door()
    };
    (door, sender)
}

#[tokio::test(start_paused = true)]
async fn thr_4_2_it_serves_tls_1_3_and_1_2_with_modern_suites() {
    for (version, expected) in [
        (&rustls::version::TLS13, ProtocolVersion::TLSv1_3),
        (&rustls::version::TLS12, ProtocolVersion::TLSv1_2),
    ] {
        for protocols in [&[][..], &[b"h2".as_slice(), b"http/1.1"]] {
            let (door, _certificate) = encrypted();
            let client = Client::of(door);
            let mut stream = agree(client.stream, version, protocols).await.unwrap();
            assert_eq!(stream.get_ref().1.protocol_version(), Some(expected));
            stream.write_all(get("/readyz").as_bytes()).await.unwrap();
            stream.flush().await.unwrap();
            assert_eq!(Answer::read(&mut stream).await.unwrap().state, 200);
        }
    }
}

/// The first message of a client of old, by hand: the library does not know how to write it.
fn hello(version: [u8; 2], suites: &[[u8; 2]]) -> Vec<u8> {
    let length = |length: usize| u8::try_from(length).unwrap();
    let suites = suites.concat();
    let mut body = version.to_vec();
    body.extend([7; 32]);
    body.push(0);
    body.extend([0, length(suites.len())]);
    body.extend(suites);
    body.extend([1, 0]);
    // The curves, their points and the signatures that a client of 1.2 says.
    let extensions = [
        &[0, 10, 0, 4, 0, 2, 0, 29][..],
        &[0, 11, 0, 2, 1, 0],
        &[0, 13, 0, 6, 0, 4, 8, 7, 4, 3],
    ]
    .concat();
    body.extend([0, length(extensions.len())]);
    body.extend(extensions);
    let message = [&[1, 0, 0, length(body.len())][..], &body].concat();
    [&[22, 3, 1, 0, length(message.len())][..], &message].concat()
}

/// What the door says of a first message, until it closes.
async fn told(first: &[u8]) -> Vec<u8> {
    let (door, _certificate) = encrypted();
    let mut client = Client::of(door);
    client.stream.write_all(first).await.unwrap();
    let mut told = Vec::new();
    client.stream.read_to_end(&mut told).await.unwrap();
    client.served.await.unwrap();
    told
}

#[tokio::test(start_paused = true)]
async fn thr_4_2_it_refuses_an_old_version_and_an_old_suite() {
    /// `TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256`.
    const MODERN: [u8; 2] = [0xc0, 0x2b];
    /// The same with CBC and SHA-1, one without forward secrecy, and one with 3DES.
    const OLD: [[u8; 2]; 3] = [[0xc0, 0x09], [0x00, 0x9c], [0x00, 0x0a]];
    const PROTOCOL_VERSION: u8 = 70;
    const HANDSHAKE_FAILURE: u8 = 40;
    // The same message with 1.2 and a modern suite goes on, so what is refused is what it says.
    assert_eq!(told_kind(&hello([3, 3], &[MODERN])).await, 22);
    for version in [[3, 0], [3, 1], [3, 2]] {
        let told = told(&hello(version, &[MODERN])).await;
        assert_eq!(told[0], 21, "{version:?}");
        assert_eq!(told[5..], [2, PROTOCOL_VERSION], "{version:?}");
    }
    let told = told(&hello([3, 3], &OLD)).await;
    assert_eq!(told[0], 21);
    assert_eq!(told[5..], [2, HANDSHAKE_FAILURE]);
}

/// The kind of the first record that the door answers.
async fn told_kind(first: &[u8]) -> u8 {
    told(first).await[0]
}

#[tokio::test(start_paused = true)]
async fn thr_4_2_what_is_not_encrypted_is_never_answered_as_http() {
    for first in [
        get("/healthz").as_bytes(),
        &[0; 100],
        &[22, 3, 1, 0xff, 0xff, 1],
    ] {
        let told = told(first).await;
        assert!(told.is_empty() || told[0] == 21, "{told:?}");
    }
    let (door, _certificate) = encrypted();
    let client = Client::of(door);
    let refused = agree(client.stream, &rustls::version::TLS13, &[b"h2"]).await;
    assert!(refused.is_err());
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_whoever_does_not_agree_on_the_encryption_has_ten_seconds() {
    for first in [&[][..], &hello([3, 3], &[[0xc0, 0x2b]])] {
        let since = Instant::now();
        told(first).await;
        assert_eq!(since.elapsed().as_secs(), 10);
    }
    let (door, _certificate) = encrypted();
    let client = Client::of(door);
    tokio::task::yield_now().await;
    let since = Instant::now();
    client.stop.send(Phase::Ending).unwrap();
    client.served.await.unwrap();
    assert_eq!(since.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn thr_4_2_a_renewed_certificate_is_used_without_a_restart() {
    let (sender, receiver) = watch::channel(certificate(1));
    let door = || Door {
        certificate: Some(receiver.clone()),
        ..door()
    };
    let presented = async || {
        let client = Client::of(door());
        let stream = agree(client.stream, &rustls::version::TLS13, &[]).await;
        let stream = stream.unwrap();
        let chain = stream.get_ref().1.peer_certificates().unwrap();
        (chain[0].to_vec(), stream, client.stop)
    };
    let (first, mut before, _stop) = presented().await;
    sender.send(certificate(2)).unwrap();
    let (second, ..) = presented().await;
    assert_ne!(first, second);
    // Whoever was already there goes on.
    before.write_all(get("/healthz").as_bytes()).await.unwrap();
    before.flush().await.unwrap();
    assert_eq!(Answer::read(&mut before).await.unwrap().state, 200);
}

#[test]
fn thr_4_2_a_certificate_that_does_not_serve_says_which_of_the_two_files_is_wrong() {
    let [one, other] = [1, 2].map(|number| InventedCertificate::new(number).unwrap());
    let read = |certificate: &str, key: &str| {
        Certificate::of_pem(certificate.as_bytes(), key.as_bytes()).map(drop)
    };
    assert_eq!(read(&one.certificate, &one.key), Ok(()));
    let chain = format!("{}{}", one.certificate, other.certificate);
    assert_eq!(read(&chain, &one.key), Ok(()));
    // One of those that follow is no certificate.
    let nothing = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";
    let after = format!("{chain}{nothing}");
    let broken = one.certificate.replacen("MI", "AA", 1);
    let cut = one.certificate.get(..100).unwrap();
    for certificate in ["", "a", cut, &broken, &after, &one.key] {
        let told = read(certificate, &one.key);
        assert_eq!(told, Err(CertificateFault::Certificate), "{certificate}");
    }
    let broken = one.key.replacen("MC", "AA", 1);
    for key in ["", "a", &one.certificate, &broken, &other.key] {
        assert_eq!(read(&one.certificate, key), Err(CertificateFault::Key));
    }
}

#[test]
fn eng_1_13_a_certificate_with_its_key_is_not_printed() {
    let printed = format!("{:?}", certificate(1));
    assert_eq!(printed, "a certificate with its key");
}
