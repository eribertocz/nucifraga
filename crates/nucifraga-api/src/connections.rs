//! Who connects: how many at once, for how long, and how each one ends.

use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

use crate::Door;
use crate::receive::{LONGEST_HEAD, MOST_HEADS, receive};
use crate::routes::routes;

/// The most at once. The others wait for a place in the queue of the system. It is under the 256 files that some systems
/// let a process have open, because the storage needs some too.
const MOST_CONNECTIONS: usize = 200;

/// To receive the heads of a request (THR-4.5), to agree on the encryption before the first one, and to wait for the next.
pub(crate) const LONGEST_WAIT: Duration = Duration::from_secs(10);

/// After it a connection serves no other request, so that nobody has a place for ever: not even whoever asks and never reads
/// what is answered. It is more than what a request may take.
pub(crate) const LONGEST_CONNECTION: Duration = Duration::from_secs(60);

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

/// Serves whoever connects until it has to end. Then nobody else is let in, what was being answered ends, and what has not
/// ended after `LONGEST_END` is cut.
pub async fn serve(listener: TcpListener, door: Door, stop: watch::Receiver<Phase>) {
    serve_at_most(MOST_CONNECTIONS, listener, door, stop).await;
}

pub(crate) async fn serve_at_most(
    most: usize,
    listener: TcpListener,
    door: Door,
    mut stop: watch::Receiver<Phase>,
) {
    let door = Arc::new(door);
    let mut connections = JoinSet::new();
    let stopping = stop.clone();
    loop {
        tokio::select! {
            biased;
            () = stopped(&mut stop) => break,
            // The places of those that ended are free again.
            Some(_) = connections.join_next() => {}
            accepted = listener.accept(), if connections.len() < most => match accepted {
                Ok((stream, _)) => {
                    connections.spawn(connection(stream, Arc::clone(&door), stopping.clone()));
                }
                Err(_) => sleep(PAUSE).await,
            },
        }
    }
    drop(listener);
    let ended = async { while connections.join_next().await.is_some() {} };
    // Whoever is late is cut, which is what leaving here does.
    timeout(LONGEST_END, ended).await.unwrap_or_default();
}

/// Waits until it has to end. It has to end also if nobody is left to say it.
async fn stopped(stop: &mut watch::Receiver<Phase>) {
    let ends = stop.wait_for(|phase| *phase == Phase::Ending).await;
    ends.map(drop).unwrap_or_default();
}

/// One connection, from its beginning to its end.
pub(crate) async fn connection<S>(stream: S, door: Arc<Door>, mut stop: watch::Receiver<Phase>)
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let certificate = door.certificate.as_ref().map(|one| one.borrow().clone());
    let Some(certificate) = certificate else {
        return requests(stream, door, stop).await;
    };
    let agreed = tokio::select! {
        () = stopped(&mut stop) => return,
        agreed = timeout(LONGEST_WAIT, certificate.0.accept(stream)) => agreed,
    };
    // To whoever does not agree, the library has already said why.
    if let Ok(Ok(stream)) = agreed {
        requests(stream, door, stop).await;
    }
}

/// The requests of a connection, one after the other.
async fn requests<S>(stream: S, door: Arc<Door>, mut stop: watch::Receiver<Phase>)
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let routes = TowerToHyperService::new(routes(Arc::clone(&door)));
    let service = service_fn(|request| receive(&door, &routes, request));
    let connection = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(LONGEST_WAIT)
        .max_headers(MOST_HEADS)
        .max_header_size(LONGEST_HEAD)
        .max_buf_size(LARGEST_BUFFER)
        // The answers of health carry nothing but the number of the request.
        .auto_date_header(false)
        .serve_connection(TokioIo::new(stream), service);
    let mut connection = pin!(connection);
    tokio::select! {
        _ = connection.as_mut() => return,
        () = stopped(&mut stop) => {}
        () = sleep(LONGEST_CONNECTION) => {}
    }
    connection.as_mut().graceful_shutdown();
    let ended = timeout(LONGEST_END, connection).await;
    // How it ended is of whoever connected, and there is nobody to tell.
    ended.unwrap_or(Ok(())).unwrap_or_default();
}
