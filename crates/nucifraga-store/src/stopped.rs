//! Why an order of `restore` stops, and what is told of it: the moment that it had reached, and not what the disk answers when it
//! is asked again (STO-4.11).

use nucifraga_ports::{StoreFailure, StoredPath};

use crate::OpenFailure;
use crate::cut::Unclear;
use crate::half_done::Unended;
use crate::lock::Unlocked;
use crate::orders::{Moment, RestoreFailure, Resumed, Unrestored, VerifyFailure};
use crate::refusal::Refused;

/// What an order ended before its own: a restore that had been cut.
pub(crate) struct Earlier {
    pub(crate) is_resumed: Resumed,
    /// What is left of it, while the disk does not let it be deleted.
    pub(crate) left: Option<StoredPath>,
}

impl Earlier {
    pub(crate) fn nothing() -> Self {
        Self {
            is_resumed: Resumed::Nothing,
            left: None,
        }
    }
}

/// Why an order stops. Without a path, what was refused is the folder of the storage itself.
#[derive(Debug)]
pub(crate) enum Stopped {
    /// It is told as it is, whatever it had done.
    Told(RestoreFailure),
    /// The disk refused this, and nothing that was asked had changed anything.
    Unbegun(Option<StoredPath>),
    /// The same, for lack of room, before `complete` was written.
    NoRoom(Option<StoredPath>),
}

impl Stopped {
    /// What is told. `unbegun` is how this order says that it changed nothing.
    pub(crate) fn told(self, unbegun: Moment, earlier: Earlier) -> Unrestored {
        let moment = match earlier.is_resumed {
            Resumed::Restore => Moment::NotBegun,
            Resumed::Nothing => unbegun,
        };
        let reason = match self {
            Self::Told(reason) => reason,
            Self::NoRoom(_) if moment == Moment::NotRestored => RestoreFailure::Full,
            Self::Unbegun(path) | Self::NoRoom(path) => RestoreFailure::Refused(moment, path),
        };
        Unrestored {
            reason,
            is_resumed: earlier.is_resumed,
            left: earlier.left.into_iter().collect(),
        }
    }
}

impl From<RestoreFailure> for Stopped {
    fn from(reason: RestoreFailure) -> Self {
        Self::Told(reason)
    }
}

impl From<VerifyFailure> for Stopped {
    fn from(failure: VerifyFailure) -> Self {
        Self::Told(RestoreFailure::Backup(failure))
    }
}

impl From<OpenFailure> for Stopped {
    fn from(failure: OpenFailure) -> Self {
        match failure {
            OpenFailure::Refused(path) => Self::Unbegun(Some(path)),
            OpenFailure::Unavailable => Self::Unbegun(None),
            failure => Self::Told(RestoreFailure::Storage(failure)),
        }
    }
}

impl From<StoreFailure> for Stopped {
    fn from(failure: StoreFailure) -> Self {
        OpenFailure::from(failure).into()
    }
}

impl From<Refused> for Stopped {
    fn from(refused: Refused) -> Self {
        if let Some(damage) = refused.damage() {
            damage.into()
        } else if refused.is_full() {
            Self::NoRoom(refused.path())
        } else {
            Self::Unbegun(refused.path())
        }
    }
}

impl From<Unlocked> for Stopped {
    fn from(unlocked: Unlocked) -> Self {
        match unlocked {
            Unlocked::Refused(refused) => refused.into(),
            Unlocked::Held => OpenFailure::Locked.into(),
        }
    }
}

impl From<Unended> for Stopped {
    fn from(unended: Unended) -> Self {
        let at =
            |moment, refused: Refused| Self::Told(RestoreFailure::Refused(moment, refused.path()));
        match unended {
            // `complete` is written, or it is only looked for.
            Unended::Unbegun(refused) => Self::Unbegun(refused.path()),
            Unended::Cut(refused) => at(Moment::Cut, refused),
            Unended::NotCertain(_, refused) => at(Moment::NotCertain, refused),
            Unended::Damaged(damage) => OpenFailure::left_by_restore(damage).into(),
        }
    }
}

impl From<Unclear> for Stopped {
    fn from(unclear: Unclear) -> Self {
        Unended::from(unclear).into()
    }
}
