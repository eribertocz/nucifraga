use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::time::{Duration, Instant};

use super::{Numbers, fault, send_until};

/// When a moment ends.
fn moment() -> Instant {
    Instant::now()
        .checked_add(Duration::from_millis(50))
        .unwrap()
}

/// A door that answers this to everybody, and what is said of it in a moment.
fn said_of(answer: &'static [u8]) -> Result<u64, String> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let door: SocketAddr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            // Whoever sent may be gone, or stay without saying anything more.
            let little = Some(Duration::from_millis(20));
            stream.set_read_timeout(little).unwrap();
            stream.read_to_end(&mut Vec::new()).unwrap_or_default();
            stream.write_all(answer).unwrap_or_default();
        }
    });
    let ends = moment();
    send_until(door, ends, 1, 2).map_err(|problem| problem.to_string())
}

#[test]
fn thr_4_5_a_door_that_answers_what_it_should_not_is_noticed() {
    assert!(said_of(b"HTTP/1.1 400 Bad Request\r\n\r\n").unwrap() > 0);
    assert!(said_of(b"").unwrap() > 0);
    let refused = said_of(b"HTTP/1.1 500 Internal Server Error\r\n\r\n").unwrap_err();
    assert!(refused.contains("of the seed 1, with: "), "{refused}");
    assert!(
        said_of(b"thread panicked")
            .unwrap_err()
            .contains("not HTTP")
    );
    assert_eq!(fault(b"HTTP/1.0 200 OK\r\nA: 500 \r\n\r\n"), None);
}

#[test]
fn thr_4_5_a_door_that_nobody_opens_is_not_taken_as_good() {
    let door = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let ends = moment();
    assert!(send_until(door, ends, 1, 2).is_err());
}

#[test]
fn thr_4_5_a_seed_gives_always_the_same_cases_and_another_one_gives_others() {
    let cases = |seed| {
        let mut numbers = Numbers(seed);
        Vec::from_iter((0..200).map(|_| numbers.case()))
    };
    assert_eq!(cases(7), cases(7));
    assert_ne!(cases(7), cases(8));
    let different = BTreeSet::from_iter(cases(7));
    assert!(different.len() > 150, "{}", different.len());
}
