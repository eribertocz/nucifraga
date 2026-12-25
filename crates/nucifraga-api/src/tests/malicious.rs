//! Whatever is sent, the connection ends, and what is answered is an answer (THR-4.5, TST-2). The cases are always the same.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::watch;

use super::invented::{Client, certificate, door};
use crate::Door;

const CASES: u64 = 3_000;

/// What the cases are made of, whole, cut and mixed.
const PIECES: [&[u8]; 24] = [
    b"GET /readyz HTTP/1.1\r\nHost: a\r\n",
    b"POST / HTTP/1.1\r\nHost: a\r\n",
    b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n",
    b"GET http://a@b:99999/ HTTP/1.0\r\n",
    b"CONNECT a:1 HTTP/1.1\r\n",
    b"a: b\r\n",
    b"Content-Length: 5\r\n",
    b"Content-Length: 99999999999\r\n",
    b"Transfer-Encoding: chunked\r\n",
    b"Expect: 100-continue\r\n",
    b"Connection: upgrade\r\nUpgrade: h2c\r\n",
    b"traceparent: 00-\xff-\r\n",
    b"Accept-Language: ;q=,,\xc3\r\n",
    b"5\r\nabcde\r\n",
    b"ffffffffffffffff\r\n",
    b"0\r\n\r\n",
    b"0\r\na: b\r\n\r\n",
    b"\r\n",
    b"\r\n\r\n",
    b"\n",
    b"\0",
    b"\xff\xfe",
    b"%00%ff",
    b"\x16\x03\x01\x00\xa5\x01",
];

/// Numbers that seem to have no order, and are the same in each run.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self, under: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let number = usize::try_from(self.0 >> 33).unwrap();
        number.checked_rem(under).unwrap()
    }

    fn bytes(&mut self) -> Vec<u8> {
        let mut bytes = Vec::new();
        // Half of them begin well, to go further.
        if self.next(2) == 0 {
            bytes.extend(PIECES[self.next(2)]);
        }
        for _ in 0..self.next(8) {
            let piece = PIECES[self.next(PIECES.len())];
            let end = match self.next(4) {
                0 => self.next(piece.len()),
                _ => piece.len(),
            };
            bytes.extend(&piece[..end]);
        }
        if !bytes.is_empty() && self.next(3) == 0 {
            let at = self.next(bytes.len());
            bytes[at] = u8::try_from(self.next(256)).unwrap();
        }
        bytes
    }
}

/// Sends it, whether or not somebody reads it, and gives what is answered until the end.
async fn end(door: Door, sent: Vec<u8>, leaves: bool) -> Vec<u8> {
    let client = Client::of(door);
    let (mut reads, mut writes) = tokio::io::split(client.stream);
    let sends = async {
        let sent = writes.write_all(&sent).await;
        if leaves {
            writes.shutdown().await.unwrap_or_default();
        }
        drop(sent);
    };
    let mut answered = Vec::new();
    let (_, read) = tokio::join!(sends, reads.read_to_end(&mut answered));
    read.unwrap();
    client.served.await.unwrap();
    answered
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_whatever_is_sent_the_connection_ends_and_says_only_http() {
    let mut numbers = Numbers(1);
    let mut states = std::collections::BTreeSet::new();
    for _ in 0..CASES {
        let sent = numbers.bytes();
        let answered = end(door(), sent.clone(), numbers.next(2) == 0).await;
        let answered = String::from_utf8(answered).unwrap();
        let is_http = answered.starts_with("HTTP/1.1 ") || answered.starts_with("HTTP/1.0 ");
        let state = answered.get(9..12).filter(|_| is_http);
        assert_eq!(state.is_none(), answered.is_empty(), "{answered}");
        assert!(!answered.contains(" 500 "));
        states.insert(state.unwrap_or_default().to_owned());
    }
    // The cases reach far enough to be of use.
    for state in ["", "200", "400", "404", "413"] {
        assert!(states.contains(state), "{state} is not in {states:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_whatever_is_sent_instead_of_the_encryption_the_connection_ends() {
    let (_renew, receiver) = watch::channel(certificate(1));
    let mut numbers = Numbers(2);
    for _ in 0..CASES / 10 {
        let door = Door {
            certificate: Some(receiver.clone()),
            ..door()
        };
        let sent = [&[0x16, 3, 1, 0][..], &numbers.bytes()].concat();
        let answered = end(door, sent, numbers.next(2) == 0).await;
        // An alert, or nothing.
        assert!(matches!(answered.first(), None | Some(21)), "{answered:?}");
    }
}
