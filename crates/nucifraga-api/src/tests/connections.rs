//! How the door begins and ends its connections (THR-4.5, ENG-1.6).

use std::io::ErrorKind;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, watch};
use tokio::time::Instant;

use super::invented::{Answer, Client, door, get};
use crate::connections::{LONGEST_END, serve_at_most};
use crate::{Door, Phase, Readiness, serve};

/// It answers when somebody gives it a permit.
struct Slow(Arc<Semaphore>);

impl Readiness for Slow {
    fn is_ready(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { self.0.acquire().await.is_ok() })
    }
}

fn slow() -> (Door, Arc<Semaphore>) {
    let gate = Arc::new(Semaphore::new(0));
    let readiness = Arc::new(Slow(Arc::clone(&gate)));
    (
        Door {
            readiness,
            ..door()
        },
        gate,
    )
}

#[tokio::test(start_paused = true)]
async fn ops_1_2_a_request_that_is_open_when_it_stops_is_answered() {
    let (door, gate) = slow();
    let mut client = Client::of(door);
    client.send(&get("/readyz")).await;
    tokio::task::yield_now().await;
    client.stop.send(Phase::Ending).unwrap();
    tokio::task::yield_now().await;
    gate.add_permits(1);
    let answer = client.answer().await;
    assert_eq!(answer.state, 200);
    assert_eq!(answer.head("connection"), Some("close"));
    assert!(client.is_closed().await);
}

#[tokio::test(start_paused = true)]
async fn ops_1_2_a_connection_without_a_request_ends_at_once_when_it_stops() {
    let mut client = Client::of(door());
    client.send(&get("/healthz")).await;
    assert_eq!(client.answer().await.state, 200);
    let since = Instant::now();
    client.stop.send(Phase::Ending).unwrap();
    client.served.await.unwrap();
    assert_eq!(since.elapsed(), Duration::ZERO);
}

/// A route that never ends does not prevent the service from ending.
#[tokio::test(start_paused = true)]
async fn ops_1_2_what_does_not_end_in_its_time_is_cut() {
    let (door, _gate) = slow();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (stop, stopping) = watch::channel(Phase::Serving);
    let served = tokio::spawn(serve(listener, door, stopping));
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream.write_all(get("/readyz").as_bytes()).await.unwrap();
    let since = Instant::now();
    stop.send(Phase::Ending).unwrap();
    served.await.unwrap();
    assert!(since.elapsed() <= LONGEST_END + Duration::from_secs(1));
}

#[tokio::test]
async fn ops_1_2_once_it_stops_nobody_else_is_let_in() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (stop, stopping) = watch::channel(Phase::Serving);
    let served = tokio::spawn(serve(listener, door(), stopping));
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream.write_all(get("/healthz").as_bytes()).await.unwrap();
    assert_eq!(Answer::read(&mut stream).await.unwrap().state, 200);
    // Whoever had to say it has gone: it is the same.
    drop(stop);
    served.await.unwrap();
    assert!(TcpStream::connect(address).await.is_err());
}

#[tokio::test]
async fn eng_1_6_beyond_the_most_at_once_the_others_wait_for_a_place() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (_stop, stopping) = watch::channel(Phase::Serving);
    tokio::spawn(serve_at_most(2, listener, door(), stopping));
    let ask = async |stream: &mut TcpStream| {
        let request = get("/healthz");
        stream.write_all(request.as_bytes()).await.unwrap();
    };
    let mut streams = Vec::new();
    for _ in 0..3 {
        let mut stream = TcpStream::connect(address).await.unwrap();
        ask(&mut stream).await;
        streams.push(stream);
    }
    let mut third = streams.pop().unwrap();
    for _ in 0..10 {
        for stream in &mut streams {
            assert_eq!(Answer::read(stream).await.unwrap().state, 200);
            ask(stream).await;
        }
    }
    let nothing = third.try_read(&mut [0]).unwrap_err();
    assert_eq!(nothing.kind(), ErrorKind::WouldBlock);
    drop(streams.pop());
    assert_eq!(Answer::read(&mut third).await.unwrap().state, 200);
}
