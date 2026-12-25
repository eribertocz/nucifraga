//! Who asks the process to stop, or to read its certificate again. What arrives while nobody waits is kept.

use std::io;

use tokio::runtime::Builder;

pub(super) use system::{Reload, Stop};

/// Somebody who may ask for something, more than once.
pub(super) trait Asks: Send {
    /// Waits until somebody asks.
    fn wait(&mut self) -> impl Future<Output = ()> + Send;
}

/// Begins to listen. What came before ended the process, as the system does.
///
/// The library listens to the system first and only then has who receives each signal, and its threads may tell the first one
/// to nobody between both. So here there is no thread: this runtime never runs, and what arrives waits for the one of the
/// service. A few instructions are left inside the library, between its handler and what this has to do, in which a signal is
/// told to nobody.
///
/// # Errors
///
/// The system does not let it.
pub(super) fn listen() -> io::Result<(Stop, Reload)> {
    let still = Builder::new_current_thread().enable_all().build()?;
    let _inside = still.enter();
    system::listen()
}

#[cfg(unix)]
mod system {
    use std::io;

    use super::Asks;
    use tokio::signal::unix::{Signal, SignalKind, signal};

    /// `SIGTERM`, or `SIGINT` from a keyboard.
    pub(crate) struct Stop {
        asked: Signal,
        keyboard: Signal,
    }

    pub(super) fn listen() -> io::Result<(Stop, Reload)> {
        let stop = Stop {
            asked: signal(SignalKind::terminate())?,
            keyboard: signal(SignalKind::interrupt())?,
        };
        Ok((stop, Reload(signal(SignalKind::hangup())?)))
    }

    impl Asks for Stop {
        async fn wait(&mut self) {
            tokio::select! {
                _ = self.asked.recv() => {}
                _ = self.keyboard.recv() => {}
            }
        }
    }

    /// `SIGHUP`, which would end whoever does not listen to it.
    pub(crate) struct Reload(Signal);

    impl Asks for Reload {
        async fn wait(&mut self) {
            self.0.recv().await;
        }
    }
}

#[cfg(windows)]
mod system {
    use std::io;

    use super::Asks;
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

    pub(super) fn listen() -> io::Result<(Stop, Reload)> {
        let stop = Stop {
            keyboard: ctrl_c()?,
            asked: ctrl_break()?,
            closed: ctrl_close()?,
            shutdown: ctrl_shutdown()?,
        };
        Ok((stop, Reload))
    }

    impl Asks for Stop {
        async fn wait(&mut self) {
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

    impl Asks for Reload {
        async fn wait(&mut self) {
            std::future::pending().await
        }
    }
}
