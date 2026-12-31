//! What a turn says of its rounds. It is apart so that the tests of `xtask`, which compares the turns, try it too.

use std::time::Duration;

/// 95 of each 100 of a round take this or less, in its best round. A hiccup of the computer spoils one round and not all,
/// and what the program does slower every few operations is in all of them.
pub(crate) fn of_95(rounds: &[Vec<Duration>]) -> Duration {
    let of_one = |round: &Vec<Duration>| {
        let mut times = round.clone();
        times.sort_unstable();
        times.get(times.len().saturating_mul(95) / 100).copied()
    };
    rounds.iter().filter_map(of_one).min().unwrap_or_default()
}
