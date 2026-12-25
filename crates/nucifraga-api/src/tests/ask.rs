//! What `probe` asks (OPS-1.2).

use std::net::SocketAddr;
use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::time::Instant;

use super::invented::{Ready, certificate, door};
use crate::{Asked, Door, Encryption, Phase, ask, serve};

async fn listener() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    (listener, address)
}

#[tokio::test]
async fn ops_1_2_it_believes_the_state_with_whatever_certificate() {
    for encryption in [Encryption::Tls, Encryption::None] {
        for (is_ready, asked) in [(true, Asked::Ready), (false, Asked::NotReady)] {
            let (listener, address) = listener().await;
            let (_renew, receiver) = watch::channel(certificate(1));
            let door = Door {
                certificate: (encryption == Encryption::Tls).then_some(receiver),
                readiness: Arc::new(Ready(is_ready.into())),
                ..door()
            };
            let (_stop, stopping) = watch::channel(Phase::Serving);
            tokio::spawn(serve(listener, door, stopping));
            for name in ["localhost:1", "other.example.com", "[::1]:1", "-"] {
                assert_eq!(ask(address, name, encryption).await, asked, "{name}");
            }
        }
    }
}

#[tokio::test]
async fn ops_1_2_nobody_or_somebody_else_is_no_answer() {
    let (closed, address) = listener().await;
    drop(closed);
    let nobody = ask(address, "a", Encryption::None).await;
    assert_eq!(nobody, Asked::Nothing);
    for said in [
        "",
        "SSH-2.0-a\r\n and more",
        "HTTP/1.1",
        "HTTP/1.1 200 OK\r\nX-Request-Id: a\r\n",
        "HTTP/1.1 200 OK\r\n\r\n",
        "HTTP/1.1 503 a\r\nother: x-request-id\r\n\r\nx-request-id: a",
    ] {
        let (listener, address) = listener().await;
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0; 60];
            assert!(stream.read(&mut request).await.unwrap() > 0);
            stream.write_all(said.as_bytes()).await.unwrap();
        });
        let asked = ask(address, "a", Encryption::None).await;
        assert_eq!(asked, Asked::Nothing, "{said}");
    }
}

/// The system lets it in, and nobody looks at it.
#[tokio::test(start_paused = true)]
async fn ops_1_2_a_service_that_hangs_is_no_answer_in_its_five_seconds() {
    let (_listener, address) = listener().await;
    for encryption in [Encryption::Tls, Encryption::None] {
        let since = Instant::now();
        assert_eq!(ask(address, "a", encryption).await, Asked::Nothing);
        assert!(since.elapsed().as_secs() < 5);
    }
}

#[tokio::test]
async fn ops_1_2_only_the_state_200_is_ready() {
    for (state, expected) in [
        ("200", Asked::Ready),
        ("2000", Asked::NotReady),
        ("20", Asked::NotReady),
        ("204", Asked::NotReady),
    ] {
        let (listener, address) = listener().await;
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            assert!(stream.read(&mut [0; 60]).await.unwrap() > 0);
            let said = format!("HTTP/1.1 {state} a\r\nX-Request-Id: a\r\n\r\n");
            stream.write_all(said.as_bytes()).await.unwrap();
        });
        assert_eq!(ask(address, "a", Encryption::None).await, expected);
    }
}
