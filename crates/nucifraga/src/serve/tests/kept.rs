//! What is said each day of the state of before a restore (STO-4.10).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use nucifraga_ports::StoreFailure;
use tokio::time::timeout;

use crate::serve::kept::{Reminder, Size};
use crate::serve::voice::Voice;
use crate::texts::Language;

/// Also if it was not there, or the disk refused it, the day before.
#[tokio::test(start_paused = true)]
async fn sto_4_10_it_is_looked_at_when_it_starts_and_each_day() {
    let looks = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&looks);
    let size: Size = Arc::new(move || match counted.fetch_add(1, Ordering::Relaxed) {
        0 => Ok(None),
        1 => Err(StoreFailure::Unavailable),
        _ => Ok(Some(1)),
    });
    let reminder = Reminder {
        configuration: PathBuf::from("nucifraga.toml"),
        storage: PathBuf::from("data"),
    };
    let voice = Voice::of(Language::English).unwrap();
    let three_days = Duration::from_secs(3 * 86_400 + 3_600);
    let ended = timeout(three_days, reminder.remind(size, &voice)).await;
    assert!(ended.is_err());
    assert_eq!(looks.load(Ordering::Relaxed), 4);
}
