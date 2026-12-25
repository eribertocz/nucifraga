//! The log never stops whoever says something (OPS-2.3).

use std::io::ErrorKind;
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
                Ok(())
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
    assert_eq!(said[998], "998");
    // What was said last is never lost.
    assert_eq!(said[999], "1004");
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

/// A disk that is full writes half of a line and refuses it. When there is room, every line that is whole is whole.
#[test]
fn ops_2_3_what_is_refused_is_counted_and_the_next_one_has_its_own_line() {
    let queue = Arc::new(Queue::new());
    let disk = Arc::new(Mutex::new((String::new(), false)));
    let [writes, tells] = [(); 2].map(|()| Arc::clone(&queue));
    let holds = Arc::clone(&disk);
    std::thread::spawn(move || {
        writes.write(
            |line| {
                let (said, is_full) = &mut *holds.lock().unwrap();
                if *is_full {
                    said.push_str(line.get(..2).unwrap());
                    return Err(ErrorKind::StorageFull.into());
                }
                said.push_str(line);
                Ok(())
            },
            |lost| tells.push(&format!("lost {lost}\n")),
        )
    });
    let say = |lines: &[&str]| {
        for line in lines {
            queue.push(line);
            queue.finish(LONG);
        }
    };
    say(&["one\n"]);
    disk.lock().unwrap().1 = true;
    say(&["two\n", "three\n", "four\n"]);
    disk.lock().unwrap().1 = false;
    say(&["five\n"]);
    let said = disk.lock().unwrap().0.clone();
    assert_eq!(said, "one\ntw\nt\nf\nfive\nlost 3\n");
}

/// The disk fills again just when it is told.
#[test]
fn ops_2_3_a_count_that_is_refused_is_not_forgotten() {
    let queue = Arc::new(Queue::new());
    let (written, reads) = sync_channel(100);
    let refused = Mutex::new(vec![false, true, false, true]);
    let [writes, tells] = [(); 2].map(|()| Arc::clone(&queue));
    std::thread::spawn(move || {
        writes.write(
            |line| match refused.lock().unwrap().pop() {
                Some(true) => Err(ErrorKind::StorageFull.into()),
                _ => {
                    written.send(line.trim().to_owned()).unwrap_or_default();
                    Ok(())
                }
            },
            |lost| tells.push(&format!("lost {lost}")),
        )
    });
    // The first one is refused, the second one is written, its count is refused, and the third one brings it again.
    for line in ["one", "two", "three"] {
        queue.push(line);
        queue.finish(LONG);
    }
    let said: Vec<String> = reads.try_iter().collect();
    assert_eq!(said, ["two", "three", "lost 1"]);
}
