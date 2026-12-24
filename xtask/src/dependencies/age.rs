//! A new version waits 7 days (TEC-4.2), and a library without versions in a year is looked at (TEC-4.5).

use std::time::{SystemTime, UNIX_EPOCH};

use super::index::Index;
use super::lock::Lock;
use super::{Manifest, SecurityFix};
use crate::finding::Finding;
use crate::problem::Problem;

const DAYS_OF_WAIT: i64 = 7;
const DAYS_OF_A_YEAR: i64 = 365;
const SECONDS_OF_A_DAY: u64 = 86_400;

/// A day, counted from the first one of 1970.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Day(i64);

impl Day {
    /// The day of a moment. One before 1970 counts as the first day.
    pub(crate) fn of(moment: SystemTime) -> Self {
        let seconds = moment
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_secs());
        Self(i64::try_from(seconds / SECONDS_OF_A_DAY).unwrap_or(i64::MAX))
    }

    /// The day of a text as `2026-12-24T10:00:00Z`, by the calendar: the year begins in March, so that the day that
    /// some years add is the last one.
    pub(super) fn read(text: &str) -> Option<Self> {
        let mut parts = text.get(..10)?.split('-').map(str::parse::<i64>);
        let (year, month, day) = (
            parts.next()?.ok()?,
            parts.next()?.ok()?,
            parts.next()?.ok()?,
        );
        let months = (0..month).count().checked_add(9)?.checked_rem(12)?;
        let year = if month <= 2 {
            year.saturating_sub(1)
        } else {
            year
        };
        let of_months = i64::try_from(months)
            .ok()?
            .saturating_mul(153)
            .saturating_add(2)
            / 5;
        let of_years = year.saturating_mul(365);
        let leaps = (year / 4)
            .saturating_sub(year / 100)
            .saturating_add(year / 400);
        let days = of_years
            .saturating_add(leaps)
            .saturating_add(of_months)
            .saturating_add(day);
        // From the first of March of the year 0 to the first day of 1970, with the day counted from 1.
        Some(Self(days.saturating_sub(719_469)))
    }

    fn until(self, other: Self) -> i64 {
        other.0.saturating_sub(self.0)
    }
}

/// It fails if the index does not know a library: an age that is not known is not taken as good.
pub(crate) fn check_ages(
    lock: &Lock,
    manifest: &Manifest,
    index: &Index,
    today: Day,
) -> Result<Vec<Finding>, Problem> {
    let mut findings = Vec::new();
    for library in lock.libraries() {
        let place = format!("Cargo.lock, {} {}", library.name, library.version);
        let versions = index.versions(&library.name)?;
        let published = versions.iter().find(|one| one.vers == library.version);
        let reason = match published.and_then(super::index::Published::day) {
            None => "the index does not say when it was published".to_owned(),
            Some(day) if day.until(today) >= DAYS_OF_WAIT => continue,
            Some(day) => format!(
                "it was published {} days ago, and a new version waits {DAYS_OF_WAIT}",
                day.until(today)
            ),
        };
        let fix = manifest
            .security_fixes()
            .iter()
            .any(|fix| fix.is_of(&library.name, &library.version));
        if !fix {
            findings.push(Finding::new("TEC-4.2", place, reason));
        }
    }
    let unjustified = manifest
        .security_fixes()
        .iter()
        .filter(|fix| fix.notice.trim().is_empty());
    findings.extend(unjustified.map(|fix| {
        Finding::new(
            "TEC-4.2",
            format!("Cargo.toml, {}", fix.library),
            "a security fix without its notice",
        )
    }));
    Ok(findings)
}

impl SecurityFix {
    fn is_of(&self, library: &str, version: &str) -> bool {
        self.library == library && self.version == version
    }
}

/// Whether somebody answers its issues is seen by a person: a year without a version is enough to look.
pub(crate) fn check_abandoned(
    manifest: &Manifest,
    index: &Index,
    today: Day,
) -> Result<Vec<Finding>, Problem> {
    let mut findings = Vec::new();
    for (library, _) in manifest.libraries() {
        let versions = index.versions(library)?;
        let last = versions
            .iter()
            .filter(|one| !one.yanked)
            .filter_map(super::index::Published::day)
            .max();
        let days = last.map(|day| day.until(today));
        if days.is_none_or(|days| days > DAYS_OF_A_YEAR) {
            let reason = match days {
                Some(days) => format!(
                    "its last version is {days} days old: see whether its issues are answered"
                ),
                None => "the index does not say when it was published".to_owned(),
            };
            findings.push(Finding::new("TEC-4.5", library, reason));
        }
    }
    Ok(findings)
}
