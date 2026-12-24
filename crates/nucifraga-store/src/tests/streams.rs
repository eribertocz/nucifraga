//! What is remembered of the streams.

use nucifraga_ports::{Known, StoreFailure};

use super::invented::stream;
use crate::layout::path;
use crate::reading::Unread;
use crate::streams::{Pending, REMEMBERED, Streams};

#[test]
fn eng_1_6_it_remembers_only_so_many_streams_and_never_forgets_a_damaged_one() {
    let mut streams = Streams::default();
    let damaged = StoreFailure::Damaged(path("streams/mission/bad"));
    let told = streams.unread(&stream("bad"), Unread::Wrong(damaged.clone()));
    assert_eq!(told, damaged);
    streams.leave_pending(&stream("refused"), Pending::Reading(Known::Nothing));
    for number in 0..REMEMBERED {
        let stream = stream(&format!("m{number}"));
        streams.remember(&stream, None);
        streams.remember_blobs(&stream);
    }
    let first = stream("m0");
    assert_eq!(streams.end(&first), Some(None));
    assert!(streams.has_blobs_on_disk(&first));
    streams.remember(&stream("one-more"), None);
    streams.remember_blobs(&stream("one-more"));
    assert_eq!(streams.end(&first), None);
    assert!(!streams.has_blobs_on_disk(&first));
    assert_eq!(streams.damage(&stream("bad")), Some(damaged));
    assert!(streams.pending(&stream("refused")).is_some());
}
