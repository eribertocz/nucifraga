//! The log never stops whoever says something (OPS-2.3).

use std::sync::mpsc::{Receiver, channel, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::serve::queue::Queue;

const LONG: Duration = Duration::from_secs(60);

/// Somebody who writes each line when the test lets it, and says what is written.
fn writer(queue: &Arc<Queue>, lets: Receiver<()>) -> Receiver<String> {
    let queue = Arc::clone(queue);
    let (written, reads) = sync_channel(2_000);
    let lets = Mutex::new(lets);
    std::thread::spawn(move || {
        let tell = written.clone();
        queue.write(
            |line| {
                // Once the test has gone, nobody holds it.
                lets.lock().unwrap().recv().unwrap_or_default();
                written.send(line.to_owned()).unwrap_or_default();
            },
            |lost| tell.send(format!("lost {lost}")).unwrap_or_default(),
        )
    });
    reads
}

#[test]
fn ops_2_3_what_does_not_fit_is_counted_and_told_when_it_is_read_again() {
    let queue = Arc::new(Queue::new());
    // Nobody writes yet: a thousand fit.
    (0..1_005).for_each(|number| queue.push(&number.to_string()));
    let (free, lets) = channel();
    let reads = writer(&queue, lets);
    drop(free);
    queue.finish(LONG);
    let said: Vec<String> = reads.try_iter().collect();
    assert_eq!(said.len(), 1_001);
    assert_eq!(said[0], "0");
    assert_eq!(said[999], "999");
    assert_eq!(said[1_000], "lost 5");
    // It is told once.
    queue.push("after");
    queue.finish(LONG);
    assert_eq!(reads.try_iter().collect::<Vec<_>>(), ["after"]);
}

#[test]
fn ops_2_3_the_end_waits_for_the_line_that_is_being_written_and_no_more_than_its_time() {
    let queue = Arc::new(Queue::new());
    let (free, lets) = channel();
    let reads = writer(&queue, lets);
    queue.push("a");
    // Nobody lets it be written.
    queue.finish(Duration::from_millis(1));
    assert!(reads.try_recv().is_err());
    free.send(()).unwrap();
    queue.finish(LONG);
    assert_eq!(reads.try_recv().unwrap(), "a");
}
