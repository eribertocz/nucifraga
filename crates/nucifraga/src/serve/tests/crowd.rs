//! When it is told that the system lets nobody else in.

use std::sync::Arc;
use std::time::Duration;

use tokio::time::advance;

use super::heard::Heard;
use crate::serve::crowd::Crowd;
use crate::serve::voice::Voice;
use crate::texts::Language;

#[tokio::test(start_paused = true)]
async fn thr_4_5_a_system_that_lets_nobody_in_is_told_once_until_it_works_for_a_minute() {
    let heard = Heard::begin();
    let crowd = Crowd::new(Arc::new(Voice::of(Language::English).unwrap()));
    // Two minutes of refusals.
    for _ in 0..1_200 {
        crowd.refused();
        advance(Duration::from_millis(100)).await;
    }
    let lines = heard.lines();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("\"level\":\"error\""));
    assert!(lines[0].contains("The system lets nobody else connect:"));
    advance(Duration::from_secs(59)).await;
    crowd.refused();
    assert_eq!(heard.lines(), [""; 0]);
    advance(Duration::from_secs(60)).await;
    crowd.refused();
    assert_eq!(heard.lines().len(), 1);
}
