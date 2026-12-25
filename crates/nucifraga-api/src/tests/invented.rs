//! Doubles of what the door needs, and whoever connects to it. The connections are in memory and the clock is that of the
//! test: it goes on only when nobody has anything else to do.

use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use nucifraga_contracts::types::error_1::Error;
use nucifraga_contracts::{Code, Identifier, Shape};
use nucifraga_ports::doubles::CountedRandomness;
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::connections::{MOST_CONNECTIONS, Served, connection};
use crate::doubles::InventedCertificate;
use crate::{Certificate, Door, Phase, Readiness, Texts, Told};

/// It is ready while this is true.
pub(super) struct Ready(pub(super) AtomicBool);

impl Readiness for Ready {
    fn is_ready(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { self.0.load(Ordering::Relaxed) })
    }
}

/// They say the code, the request and the languages, so that a test sees what they were asked for.
struct Echo;

impl Texts for Echo {
    fn told(&self, code: Code, request: &Identifier, languages: Option<&str>) -> Option<Told> {
        Some(Told {
            message: format!("{code:?}"),
            did_not_happen: languages.unwrap_or("no language").to_owned(),
            what_to_do: request.as_str().to_owned(),
        })
    }
}

/// One that is ready, and speaks without encryption.
pub(super) fn door() -> Door {
    Door {
        certificate: None,
        places: MOST_CONNECTIONS,
        readiness: Arc::new(Ready(true.into())),
        texts: Arc::new(Echo),
        crowded: Box::new(|| {}),
        randomness: Box::new(CountedRandomness::default()),
    }
}

/// The invented certificate with this number, as the door uses it.
pub(super) fn certificate(number: u8) -> Certificate {
    let invented = InventedCertificate::new(number).unwrap();
    Certificate::of_pem(invented.certificate.as_bytes(), invented.key.as_bytes()).unwrap()
}

/// Whoever is connected.
pub(super) struct Client {
    pub(super) stream: DuplexStream,
    /// Ends when the door has done with the connection.
    pub(super) served: JoinHandle<()>,
    /// Says to the door that it has to stop.
    pub(super) stop: watch::Sender<Phase>,
}

impl Client {
    /// Between both there is room for only a few bytes, so nobody sends what the other does not read.
    pub(super) fn of(door: Door) -> Self {
        let (stream, other) = duplex(1024);
        let (stop, stopping) = watch::channel(Phase::Serving);
        let served = tokio::spawn(connection(other, Arc::new(Served::new(door)), stopping));
        Self {
            stream,
            served,
            stop,
        }
    }

    pub(super) async fn send(&mut self, text: &str) {
        self.stream.write_all(text.as_bytes()).await.unwrap();
    }

    /// The next answer.
    pub(super) async fn answer(&mut self) -> Answer {
        Answer::read(&mut self.stream).await.unwrap()
    }

    /// Whether the door closes without saying anything else.
    pub(super) async fn is_closed(&mut self) -> bool {
        let mut rest = Vec::new();
        self.stream.read_to_end(&mut rest).await.unwrap();
        rest.is_empty()
    }
}

/// An answer of HTTP.
#[derive(Debug)]
pub(super) struct Answer {
    pub(super) state: u16,
    /// In small letters and in order.
    pub(super) heads: Vec<(String, String)>,
    pub(super) body: Vec<u8>,
}

impl Answer {
    /// Nothing, if the connection ends before.
    pub(super) async fn read(stream: &mut (impl AsyncReadExt + Unpin)) -> Option<Self> {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(stream.read_u8().await.ok()?);
        }
        let head = String::from_utf8(head).unwrap();
        let mut lines = head.trim_end().split("\r\n");
        let state = lines.next().unwrap().strip_prefix("HTTP/1.1 ").unwrap();
        let heads = lines.map(|line| {
            let (name, value) = line.split_once(": ").unwrap();
            (name.to_lowercase(), value.to_owned())
        });
        let mut answer = Self {
            state: state.get(..3).unwrap().parse().unwrap(),
            heads: heads.collect(),
            body: Vec::new(),
        };
        answer.heads.sort();
        let length = answer.head("content-length").unwrap_or("0");
        answer.body = vec![0; length.parse().unwrap()];
        stream.read_exact(&mut answer.body).await.ok()?;
        Some(answer)
    }

    pub(super) fn head(&self, name: &str) -> Option<&str> {
        let mut heads = self.heads.iter().filter(|(one, _)| one == name);
        let found = heads.next().map(|(_, value)| value.as_str());
        assert!(heads.next().is_none(), "{name} is there twice");
        found
    }

    pub(super) fn names(&self) -> Vec<&str> {
        self.heads.iter().map(|(name, _)| name.as_str()).collect()
    }

    pub(super) fn error(&self) -> Error {
        assert_eq!(self.head("content-type"), Some("application/json"));
        Error::read(&self.body).unwrap()
    }
}

/// What a door answers to one request, whole and by itself.
pub(super) async fn asked(door: Door, request: &str) -> Answer {
    let mut client = Client::of(door);
    client.send(request).await;
    client.answer().await
}

pub(super) fn get(path: &str) -> String {
    format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n")
}
