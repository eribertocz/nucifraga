//! That what there was before a restore is still there (STO-4.10): nobody deletes it by itself, and it takes room.

use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use nucifraga_ports::StoreFailure;
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use super::voice::Voice;
use crate::restore::what_is_kept;

const EACH: Duration = Duration::from_secs(86_400);

/// How many bytes it has, if there is something. It may take long: it looks at each file.
pub(super) type Size = Arc<dyn Fn() -> Result<Option<u64>, StoreFailure> + Send + Sync>;

/// Says it at the start and each day.
pub(super) struct Reminder {
    /// Those with which it is read.
    pub(super) configuration: PathBuf,
    pub(super) storage: PathBuf,
}

impl Reminder {
    pub(super) async fn remind(&self, size: Size, voice: &Voice) -> Infallible {
        loop {
            let size = Arc::clone(&size);
            match spawn_blocking(move || size()).await {
                Ok(Ok(Some(size))) => {
                    voice.note(
                        "restore.kept",
                        &what_is_kept(&self.configuration, Some(size)),
                    );
                }
                Ok(Err(failure)) => {
                    // What refuses is something that is there.
                    if matches!(failure, StoreFailure::Refused(_)) {
                        let values = what_is_kept(&self.configuration, None);
                        voice.note("restore.kept-unknown", &values);
                    }
                    voice.closed(&[failure], &self.storage);
                }
                Ok(Ok(None)) | Err(_) => {}
            }
            sleep(EACH).await;
        }
    }
}
