//! Random input against the door of the program that is delivered, for as long as it is asked (THR-4.5). The tests of the
//! door send always the same cases; this sends others each night, over the network of the computer.

use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::files::{empty, problem};
use super::installation::Installation;
use crate::problem::Problem;

/// How many connect at the same time.
const AT_ONCE: u64 = 16;
/// The service closes whoever says nothing in 60 seconds, and nobody waits longer for it.
const PATIENCE: Duration = Duration::from_secs(90);

/// What the cases are made of, whole, cut and mixed.
const PIECES: [&[u8]; 20] = [
    b"GET /readyz HTTP/1.1\r\nHost: a\r\n",
    b"POST /healthz HTTP/1.1\r\nHost: a\r\n",
    b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n",
    b"GET http://a@b:99999/ HTTP/1.0\r\n",
    b"CONNECT a:1 HTTP/1.1\r\n",
    b"Content-Length: 5\r\n",
    b"Content-Length: 99999999999\r\n",
    b"Transfer-Encoding: chunked\r\n",
    b"Expect: 100-continue\r\n",
    b"Connection: upgrade\r\nUpgrade: h2c\r\n",
    b"traceparent: 00-\xff-\r\n",
    b"5\r\nabcde\r\n",
    b"ffffffffffffffff\r\n",
    b"0\r\n\r\n",
    b"\r\n",
    b"\r\n\r\n",
    b"\0",
    b"\xff\xfe",
    b"%00%ff",
    b"\x16\x03\x01\x00\xa5\x01",
];

/// Numbers that seem to have no order. The same seed gives the same ones, so that what fails is repeated.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self, under: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let number = usize::try_from(self.0 >> 33).unwrap_or_default();
        number.checked_rem(under).unwrap_or_default()
    }

    /// What one connection sends.
    fn case(&mut self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for _ in 0..self.next(9) {
            let piece = PIECES.get(self.next(PIECES.len())).copied();
            let piece = piece.unwrap_or_default();
            let cut = self.next(4) == 0;
            let end = if cut {
                self.next(piece.len())
            } else {
                piece.len()
            };
            bytes.extend(piece.iter().take(end));
        }
        // Bytes without any form, a few or many.
        if self.next(4) == 0 {
            let length = [16, 1_024, 40_960].get(self.next(3)).copied();
            for _ in 0..self.next(length.unwrap_or(1)) {
                bytes.push(u8::try_from(self.next(256)).unwrap_or_default());
            }
        }
        bytes
    }
}

/// Starts the program and sends to it for this time. It fails if a connection does not end, if what is answered is not an
/// answer, or if the service is not as well as at the beginning.
pub(super) fn send(
    folder: &Path,
    sheet: Value,
    program: &Path,
    lasts: Duration,
    seed: u64,
) -> Result<u64, Problem> {
    let whole = |path: &Path| std::path::absolute(path).map_err(|error| problem(path, error));
    let (folder, program) = (&whole(folder)?, &whole(program)?);
    let installation = Installation::new(empty(folder)?, sheet)?;
    let running = installation.start(program)?;
    let ends = Instant::now().checked_add(lasts);
    let ends = ends.ok_or_else(|| Problem::new("random", "it lasts too long"))?;
    let door = SocketAddr::from(([127, 0, 0, 1], installation.port()));
    let sent = std::thread::scope(|threads| {
        let each: Vec<_> = (0..AT_ONCE)
            .map(|number| threads.spawn(move || send_until(door, ends, seed, number)))
            .collect();
        let sent = each.into_iter().map(|one| {
            let ended = one.join();
            ended.unwrap_or_else(|_| Err(Problem::new("random", "a thread of the test failed")))
        });
        sent.sum::<Result<u64, Problem>>()
    })?;
    installation.run(program, "probe")?;
    installation.stop(running)?;
    Ok(sent)
}

/// `seed` is that of the command, which gives the same cases again, and `number` that of the connection among those at once.
fn send_until(door: SocketAddr, ends: Instant, seed: u64, number: u64) -> Result<u64, Problem> {
    let mut numbers = Numbers(seed.wrapping_mul(AT_ONCE).wrapping_add(number));
    let mut sent: u64 = 0;
    while Instant::now() < ends {
        let case = numbers.case();
        // Some say nothing more and do not leave.
        let leaves = numbers.next(500) != 0;
        let answered = exchange(door, &case, leaves);
        let reason = match &answered {
            Ok(answered) => fault(answered).map(str::to_owned),
            Err(error) => Some(error.to_string()),
        };
        if let Some(reason) = reason {
            let case = case.escape_ascii();
            let reason = format!("{reason}\nafter {sent} cases of the seed {seed}, with: {case}");
            return Err(Problem::new("random", reason));
        }
        sent = sent.saturating_add(1);
    }
    Ok(sent)
}

/// Sends a case and gives what is answered until the end. Whoever is refused may be cut while it still sends.
fn exchange(door: SocketAddr, case: &[u8], leaves: bool) -> std::io::Result<Vec<u8>> {
    let cut = |error: std::io::Error| match error.kind() {
        ErrorKind::BrokenPipe
        | ErrorKind::ConnectionAborted
        | ErrorKind::ConnectionReset
        | ErrorKind::NotConnected => Ok(()),
        _ => Err(error),
    };
    let mut stream = TcpStream::connect(door)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    stream.write_all(case).or_else(cut)?;
    if leaves {
        stream.shutdown(Shutdown::Write).or_else(cut)?;
    }
    let mut answered = Vec::new();
    stream.read_to_end(&mut answered).map(drop).or_else(cut)?;
    Ok(answered)
}

/// What is wrong in what was answered. Nothing at all is an answer too.
fn fault(answered: &[u8]) -> Option<&'static str> {
    if answered.is_empty() {
        return None;
    }
    if !(answered.starts_with(b"HTTP/1.1 ") || answered.starts_with(b"HTTP/1.0 ")) {
        return Some("it answers something that is not HTTP");
    }
    let state = answered.get(9..12);
    (state == Some(b"500")).then_some("it says that something failed inside")
}

#[cfg(test)]
mod tests;
