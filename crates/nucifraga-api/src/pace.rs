//! How long a connection may go without doing anything (THR-4.5). An answer that lasts has no limit while whoever asked for it
//! receives it.

use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::Notify;
use tokio::time::{Instant, sleep_until};

/// To receive the heads of a request, since they begin or, for the first one, since the connection does.
const LONGEST_HEADS: Duration = Duration::from_secs(10);

/// Without anything that comes or goes, and without a request that is being answered.
const LONGEST_SILENCE: Duration = Duration::from_secs(60);

/// What a connection does now. Its stream and its requests say it, and `is_over` looks at it.
pub(crate) struct Pace {
    state: Mutex<State>,
    changed: Notify,
}

struct State {
    doing: Doing,
    /// When something last came or went.
    moved: Instant,
}

#[derive(Clone, Copy)]
enum Doing {
    /// It receives the heads of a request that began then.
    Heads(Instant),
    /// It receives a body, which has its own limit, or decides an answer.
    Answering,
    /// Neither: it waits for a request, or for whoever asked to receive what was answered.
    Nothing,
}

impl Pace {
    /// A connection that begins now, with its first heads.
    pub(crate) fn new() -> Self {
        let now = Instant::now();
        Self {
            state: Mutex::new(State {
                doing: Doing::Heads(now),
                moved: now,
            }),
            changed: Notify::new(),
        }
    }

    /// The heads have arrived, until its answer is dropped.
    pub(crate) fn answers(&self) -> Answers<'_> {
        self.does(Doing::Answering);
        Answers(self)
    }

    /// Waits until its time is over.
    pub(crate) async fn is_over(&self) {
        loop {
            let limit = self.limit();
            let over = async {
                match limit {
                    Some(limit) => sleep_until(limit).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                () = over => {
                    // It may have moved meanwhile.
                    if self.limit().is_some_and(|limit| limit <= Instant::now()) {
                        return;
                    }
                }
                () = self.changed.notified() => {}
            }
        }
    }

    fn limit(&self) -> Option<Instant> {
        let state = self.state();
        match state.doing {
            Doing::Heads(since) => since.checked_add(LONGEST_HEADS),
            Doing::Answering => None,
            Doing::Nothing => state.moved.checked_add(LONGEST_SILENCE),
        }
    }

    fn does(&self, doing: Doing) {
        let mut state = self.state();
        state.doing = doing;
        state.moved = Instant::now();
        drop(state);
        self.changed.notify_one();
    }

    /// What comes when it does nothing are the heads of another request.
    fn received(&self) {
        let doing = self.state().doing;
        match doing {
            Doing::Nothing => self.does(Doing::Heads(Instant::now())),
            Doing::Heads(_) | Doing::Answering => {}
        }
    }

    fn sent(&self) {
        self.state().moved = Instant::now();
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// While it lives, a request is being answered.
pub(crate) struct Answers<'a>(&'a Pace);

impl Drop for Answers<'_> {
    fn drop(&mut self) {
        self.0.does(Doing::Nothing);
    }
}

/// A stream that says when something comes or goes.
pub(crate) struct Paced<S> {
    pub(crate) stream: S,
    pub(crate) pace: Arc<Pace>,
}

impl<S: AsyncRead + Unpin> AsyncRead for Paced<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        task: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buffer.filled().len();
        ready!(Pin::new(&mut self.stream).poll_read(task, buffer))?;
        if buffer.filled().len() > before {
            self.pace.received();
        }
        Poll::Ready(Ok(()))
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Paced<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        task: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let sent = ready!(Pin::new(&mut self.stream).poll_write(task, bytes))?;
        self.pace.sent();
        Poll::Ready(Ok(sent))
    }

    fn poll_flush(mut self: Pin<&mut Self>, task: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(task)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, task: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(task)
    }
}
