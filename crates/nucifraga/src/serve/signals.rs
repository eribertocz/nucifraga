//! Who asks the process to stop, or to read its certificate again. What arrives while nobody waits is kept.

use std::io;

pub(super) use system::{Reload, Stop};

/// Begins to listen. Before this, the system ends the process by itself.
///
/// # Errors
///
/// The system does not let it.
pub(super) fn listen() -> io::Result<(Stop, Reload)> {
    Ok((Stop::new()?, Reload::new()?))
}

#[cfg(unix)]
mod system {
    use std::io;

    use tokio::signal::unix::{Signal, SignalKind, signal};

    /// `SIGTERM`, or `SIGINT` from a keyboard.
    pub(crate) struct Stop {
        asked: Signal,
        keyboard: Signal,
    }

    impl Stop {
        pub(super) fn new() -> io::Result<Self> {
            Ok(Self {
                asked: signal(SignalKind::terminate())?,
                keyboard: signal(SignalKind::interrupt())?,
            })
        }

        pub(crate) async fn wait(&mut self) {
            tokio::select! {
                _ = self.asked.recv() => {}
                _ = self.keyboard.recv() => {}
            }
        }
    }

    /// `SIGHUP`, which would end whoever does not listen to it.
    pub(crate) struct Reload(Signal);

    impl Reload {
        pub(super) fn new() -> io::Result<Self> {
            signal(SignalKind::hangup()).map(Self)
        }

        pub(crate) async fn wait(&mut self) {
            self.0.recv().await;
        }
    }
}

#[cfg(windows)]
mod system {
    use std::io;

    use tokio::signal::windows::{
        CtrlBreak, CtrlC, CtrlClose, CtrlShutdown, ctrl_break, ctrl_c, ctrl_close, ctrl_shutdown,
    };

    /// What the console says: from a keyboard, from another program, because it is closed or because the computer is.
    pub(crate) struct Stop {
        keyboard: CtrlC,
        asked: CtrlBreak,
        closed: CtrlClose,
        shutdown: CtrlShutdown,
    }

    impl Stop {
        pub(super) fn new() -> io::Result<Self> {
            Ok(Self {
                keyboard: ctrl_c()?,
                asked: ctrl_break()?,
                closed: ctrl_close()?,
                shutdown: ctrl_shutdown()?,
            })
        }

        pub(crate) async fn wait(&mut self) {
            tokio::select! {
                _ = self.keyboard.recv() => {}
                _ = self.asked.recv() => {}
                _ = self.closed.recv() => {}
                _ = self.shutdown.recv() => {}
            }
        }
    }

    /// Windows has no signal for it: the files are looked at from time to time (CFG-1.2).
    pub(crate) struct Reload;

    impl Reload {
        #[expect(clippy::unnecessary_wraps, reason = "the other systems may refuse it")]
        pub(super) fn new() -> io::Result<Self> {
            Ok(Self)
        }

        pub(crate) async fn wait(&mut self) {
            std::future::pending().await
        }
    }
}
