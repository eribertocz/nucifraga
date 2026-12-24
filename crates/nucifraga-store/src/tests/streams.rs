//! What is remembered of the streams.

use nucifraga_ports::StoreFailure;

use super::invented::stream;
use crate::layout::path;
use crate::streams::{REMEMBERED, Seen, Streams};

#[test]
fn eng_1_6_it_remembers_only_so_many_streams_and_never_forgets_a_damaged_one() {
    let mut streams = Streams::default();
    let damaged = StoreFailure::Damaged(path("streams/mission/bad"));
    assert_eq!(streams.close(&stream("bad"), damaged.clone()), damaged);
    for number in 0..REMEMBERED {
        let stream = stream(&format!("m{number}"));
        streams.remember(&stream, Seen::Nothing);
        streams.remember_blobs(&stream);
    }
    let first = stream("m0");
    assert_eq!(streams.recall(&first), Ok(Some(Seen::Nothing)));
    assert!(streams.has_blobs_on_disk(&first));
    streams.remember(&stream("one-more"), Seen::Gone);
    streams.remember_blobs(&stream("one-more"));
    assert_eq!(streams.recall(&first), Ok(None));
    assert!(!streams.has_blobs_on_disk(&first));
    assert_eq!(streams.recall(&stream("bad")), Err(damaged));
}
