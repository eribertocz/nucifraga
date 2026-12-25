//! Doubles for the tests: a certificate that nobody issued, for whoever needs one that a library of TLS admits.

use rustls::crypto::aws_lc_rs::sign::any_supported_type;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{SignatureAlgorithm, SignatureScheme};

/// A certificate with its key, both in PEM. It lasts from 2026 to 2049, and signs itself.
#[derive(Clone)]
pub struct InventedCertificate {
    /// The content of the file of the certificate.
    pub certificate: String,
    /// The content of the file of its key.
    pub key: String,
}

const SEQUENCE: u8 = 0x30;
const SET: u8 = 0x31;
const INTEGER: u8 = 0x02;
const BIT_STRING: u8 = 0x03;
const OCTET_STRING: u8 = 0x04;
const NAME: u8 = 0x06;
const UTF8: u8 = 0x0c;
const TIME: u8 = 0x17;
/// The places that a certificate has for its version and for its extensions.
const VERSION: u8 = 0xa0;
const EXTENSIONS: u8 = 0xa3;
/// A name of the network, in the list of alternative ones.
const DNS: u8 = 0x82;

const ED25519: [u8; 3] = [0x2b, 0x65, 0x70];
const COMMON_NAME: [u8; 3] = [0x55, 0x04, 0x03];
const ALTERNATIVE_NAME: [u8; 3] = [0x55, 0x1d, 0x11];

impl InventedCertificate {
    /// One of `localhost`. That of the same number has always the same bytes.
    #[expect(clippy::missing_panics_doc, reason = "it is only for tests")]
    #[expect(clippy::unwrap_used, reason = "it is only for tests")]
    pub fn new(number: u8) -> Self {
        let algorithm = der(SEQUENCE, &[&der(NAME, &[&ED25519])]);
        let secret = der(OCTET_STRING, &[&der(OCTET_STRING, &[&[number; 32]])]);
        let key = der(SEQUENCE, &[&der(INTEGER, &[&[0]]), &algorithm, &secret]);
        let signing = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(key.clone()));
        let signing = any_supported_type(&signing).unwrap();
        assert_eq!(signing.algorithm(), SignatureAlgorithm::ED25519);
        let name = [
            der(NAME, &[&COMMON_NAME]),
            der(UTF8, &[b"invented for a test"]),
        ];
        let name = der(SEQUENCE, &[&name[0], &name[1]]);
        let name = der(SEQUENCE, &[&der(SET, &[&name])]);
        let dates = ["260101000000Z", "491231235959Z"].map(|date| der(TIME, &[date.as_bytes()]));
        let names = der(SEQUENCE, &[&der(DNS, &[b"localhost"])]);
        let extension = [
            der(NAME, &[&ALTERNATIVE_NAME]),
            der(OCTET_STRING, &[&names]),
        ];
        let extension = der(SEQUENCE, &[&extension[0], &extension[1]]);
        let content = der(
            SEQUENCE,
            &[
                &der(VERSION, &[&der(INTEGER, &[&[2]])]),
                &der(INTEGER, &[&[1]]),
                &algorithm,
                &name,
                &der(SEQUENCE, &[&dates[0], &dates[1]]),
                &name,
                signing.public_key().unwrap().as_ref(),
                &der(EXTENSIONS, &[&der(SEQUENCE, &[&extension])]),
            ],
        );
        let signer = signing.choose_scheme(&[SignatureScheme::ED25519]).unwrap();
        let signature = signer.sign(&content).unwrap();
        let signature = der(BIT_STRING, &[&[0], &signature]);
        let certificate = der(SEQUENCE, &[&content, &algorithm, &signature]);
        Self {
            certificate: pem("CERTIFICATE", &certificate),
            key: pem("PRIVATE KEY", &key),
        }
    }
}

/// Something of DER: its kind, its length and its parts.
fn der(kind: u8, parts: &[&[u8]]) -> Vec<u8> {
    let content = parts.concat();
    let [.., high, low] = content.len().to_be_bytes();
    let length = match (high, low) {
        (0, 0..=0x7f) => vec![low],
        (0, _) => vec![0x81, low],
        _ => vec![0x82, high, low],
    };
    [vec![kind], length, content].concat()
}

fn pem(kind: &str, content: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = format!("-----BEGIN {kind}-----\n");
    for line in content.chunks(48) {
        for three in line.chunks(3) {
            let bits = (0..3).fold(0_u32, |bits, at| {
                (bits << 8) | u32::from(three.get(at).copied().unwrap_or_default())
            });
            for (at, shift) in [18, 12, 6, 0].into_iter().enumerate() {
                let sextet = usize::try_from((bits >> shift) & 0x3f).unwrap_or_default();
                let letter = LETTERS.get(sextet).copied().unwrap_or_default();
                text.push(if at > three.len() { '=' } else { letter.into() });
            }
        }
        text.push('\n');
    }
    text.push_str(&format!("-----END {kind}-----\n"));
    text
}
