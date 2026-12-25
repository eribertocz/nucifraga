//! Who connects: how many at once, for how long, and how each one ends.

use std::io::{self, ErrorKind};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use hyper_util::service::TowerToHyperService;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

use crate::Door;
use crate::pace::{Pace, Paced};
use crate::receive::{LONGEST_HEAD, MOST_HEADS, Unanswered, and_close, receive};
use crate::routes::routes;

/// The most at once (THR-4.5), so that they never take the files that the storage needs. The others wait for a place in the
/// queue of the system.
pub const MOST_CONNECTIONS: usize = 500;

/// To agree on the encryption.
const LONGEST_AGREEMENT: Duration = Duration::from_secs(10);

/// What the requests that are being answered have to end. It leaves time for the rest of the end of the service, which has 30
/// seconds.
pub(crate) const LONGEST_END: Duration = Duration::from_secs(20);

/// While the system gives no more connections, because it has no more files or for another reason of its own.
const PAUSE: Duration = Duration::from_millis(100);

/// What is kept of what a connection sends and nobody has read yet.
const LARGEST_BUFFER: usize = 64 * 1024;

/// What the door has to do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    /// To serve whoever connects.
    Serving,
    /// To end.
    Ending,
}

/// The door while it serves.
pub(crate) struct Served {
    pub(crate) door: Door,
    /// Whether every place is taken. Then each answer is the last one of its connection, so that nobody keeps a place by
    /// asking without end.
    pub(crate) is_full: AtomicBool,
}

impl Served {
    pub(crate) fn new(door: Door) -> Self {
        Self {
            door,
            is_full: false.into(),
        }
    }
}

/// Serves whoever connects until it has to end. Then nobody else is let in, what was being answered ends, and what has not
/// ended after `LONGEST_END` is cut.
pub async fn serve(listener: TcpListener, door: Door, mut stop: watch::Receiver<Phase>) {
    let served = Arc::new(Served::new(door));
    let mut connections = JoinSet::new();
    let stopping = stop.clone();
    loop {
        let is_full = connections.len() >= served.door.places;
        served.is_full.store(is_full, Ordering::Relaxed);
        tokio::select! {
            biased;
            () = stopped(&mut stop) => break,
            // The places of those that ended are free again.
            Some(_) = connections.join_next() => {}
            accepted = listener.accept(), if !is_full => match accepted {
                Ok((stream, _)) => {
                    connections.spawn(connection(stream, Arc::clone(&served), stopping.clone()));
                }
                // Whoever was coming has gone.
                Err(refused) if is_of_whoever_connects(&refused) => {}
                Err(_) => {
                    (served.door.crowded)();
                    sleep(PAUSE).await;
                }
            },
        }
    }
    drop(listener);
    // Each one knows that it has to end, and when it has to be cut.
    while connections.join_next().await.is_some() {}
}

fn is_of_whoever_connects(refused: &io::Error) -> bool {
    use ErrorKind::{ConnectionAborted, ConnectionReset};
    matches!(refused.kind(), ConnectionAborted | ConnectionReset)
}

/// Waits until it has to end. It has to end also if nobody is left to say it.
async fn stopped(stop: &mut watch::Receiver<Phase>) {
    let ends = stop.wait_for(|phase| *phase == Phase::Ending).await;
    ends.map(drop).unwrap_or_default();
}

/// One connection, from its beginning to its end.
pub(crate) async fn connection<S>(stream: S, served: Arc<Served>, mut stop: watch::Receiver<Phase>)
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let certificate = served
        .door
        .certificate
        .as_ref()
        .map(|one| one.borrow().clone());
    let Some(certificate) = certificate else {
        return requests(stream, served, stop).await;
    };
    let agreed = tokio::select! {
        () = stopped(&mut stop) => return,
        agreed = timeout(LONGEST_AGREEMENT, certificate.0.accept(stream)) => agreed,
    };
    // To whoever does not agree, the library has already said why.
    if let Ok(Ok(stream)) = agreed {
        requests(stream, served, stop).await;
    }
}

/// The requests of a connection, one after the other.
async fn requests<S>(stream: S, served: Arc<Served>, mut stop: watch::Receiver<Phase>)
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let pace = Arc::new(Pace::new());
    let stream = Paced {
        stream,
        pace: Arc::clone(&pace),
    };
    let routes = TowerToHyperService::new(routes(Arc::clone(&served)));
    let service = service_fn(async |request| {
        let _answers = pace.answers();
        let answer = receive(&served.door, &routes, request).await?;
        Ok::<_, Unanswered>(if served.is_full.load(Ordering::Relaxed) {
            and_close(answer)
        } else {
            answer
        })
    });
    let connection = http1::Builder::new()
        // The limits of time are those of `Pace`.
        .header_read_timeout(None)
        .max_headers(MOST_HEADS)
        .max_header_size(LONGEST_HEAD)
        .max_buf_size(LARGEST_BUFFER)
        // Whoever has nothing else to send may still wait for the answer.
        .half_close(true)
        .serve_connection(TokioIo::new(stream), service);
    let mut connection = pin!(connection);
    tokio::select! {
        _ = connection.as_mut() => return,
        () = pace.is_over() => return,
        () = stopped(&mut stop) => {}
    }
    connection.as_mut().graceful_shutdown();
    let ended = async {
        tokio::select! {
            _ = connection => {}
            () = pace.is_over() => {}
        }
    };
    // How it ended is of whoever connected, and there is nobody to tell.
    timeout(LONGEST_END, ended).await.unwrap_or_default();
}
