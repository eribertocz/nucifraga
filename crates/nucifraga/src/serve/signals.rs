//! Who asks the process to stop, or to read its certificate again. What arrives while nobody waits is kept.

pub(super) use system::{Reload, Stop, listen};

#[cfg(unix)]
mod system {
    use std::io;

    use tokio::signal::unix::{Signal, SignalKind, signal};

    /// `SIGTERM`, or `SIGINT` from a keyboard.
    pub(crate) struct Stop {
        asked: Signal,
        keyboard: Signal,
    }

    /// Begins to listen. Before this, the system ends the process by itself.
    ///
    /// # Errors
    ///
    /// The system does not let it.
    pub(crate) fn listen() -> io::Result<(Stop, Reload)> {
        let stop = Stop {
            asked: signal(SignalKind::terminate())?,
            keyboard: signal(SignalKind::interrupt())?,
        };
        Ok((stop, Reload(signal(SignalKind::hangup())?)))
    }

    impl Stop {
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

    /// Begins to listen. Before this, the system ends the process by itself.
    ///
    /// # Errors
    ///
    /// The system does not let it.
    pub(crate) fn listen() -> io::Result<(Stop, Reload)> {
        let stop = Stop {
            keyboard: ctrl_c()?,
            asked: ctrl_break()?,
            closed: ctrl_close()?,
            shutdown: ctrl_shutdown()?,
        };
        Ok((stop, Reload))
    }

    impl Stop {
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
        pub(crate) async fn wait(&mut self) {
            std::future::pending().await
        }
    }
}
