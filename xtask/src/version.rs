//! Semantic versions (FLU-1.5).

use crate::finding::Finding;

/// A version as `1.2.3` or `1.2.3-rc.1`. A trial goes before its release.
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Version {
    numbers: [u64; 3],
    released: Stage,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Stage {
    Trial(Vec<Part>),
    Release,
}

/// A number goes before a word, and a number is compared as a number.
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Part {
    Number(u64),
    Word(String),
}

impl Version {
    /// The version of a tag as `v1.2.3`. Any other tag has none.
    pub(crate) fn of_tag(tag: &str) -> Option<Self> {
        let version = tag.strip_prefix('v')?;
        let (numbers, trial) = match version.split_once('-') {
            Some((numbers, trial)) => (numbers, Some(trial)),
            None => (version, None),
        };
        let mut parts = numbers.split('.').map(number);
        let numbers = [parts.next()??, parts.next()??, parts.next()??];
        let released = match trial {
            None => Stage::Release,
            Some(trial) => Stage::Trial(trial.split('.').map(part).collect::<Option<_>>()?),
        };
        parts.next().is_none().then_some(Self { numbers, released })
    }
}

/// Without zeros before it, so that each version is written in one way.
fn number(text: &str) -> Option<u64> {
    let simple = text == "0" || !text.starts_with('0');
    let digits = text.chars().all(|one| one.is_ascii_digit());
    if simple && digits {
        text.parse().ok()
    } else {
        None
    }
}

fn part(text: &str) -> Option<Part> {
    if text.chars().all(|one| one.is_ascii_digit()) {
        return number(text).map(Part::Number);
    }
    let plain = text
        .chars()
        .all(|one| one.is_ascii_alphanumeric() || one == '-');
    plain.then(|| Part::Word(text.to_owned()))
}

/// What is published has a tag with a semantic version.
pub(crate) fn check_tag(tag: &str) -> Option<Finding> {
    let reason = "it is not a semantic version, as `v1.2.3`: nothing is published";
    Version::of_tag(tag)
        .is_none()
        .then(|| Finding::new("FLU-1.5", tag, reason))
}

#[cfg(test)]
mod tests {
    use super::{Version, check_tag};

    #[test]
    fn flu_1_5_a_tag_that_is_not_a_semantic_version_does_not_publish() {
        for tag in [
            "",
            "v",
            "0.1.0",
            "v1",
            "v1.2",
            "v1.2.3.4",
            "v01.2.3",
            "v1.2.x",
            "v1.2.3-",
            "v1.2.3-a..b",
            "v1.2.3-01",
            "v1.2.3 ",
            "latest",
            "v+1.2.3",
        ] {
            let finding = check_tag(tag).map(|finding| finding.to_string());
            assert!(
                finding.is_some_and(|text| text.contains("FLU-1.5")),
                "{tag:?}"
            );
        }
        for tag in ["v0.1.0", "v10.20.30", "v1.0.0-rc.1", "v1.0.0-0-a"] {
            assert!(check_tag(tag).is_none(), "{tag:?}");
        }
    }

    #[test]
    fn flu_1_5_versions_have_their_order() {
        let order = [
            "v0.9.0",
            "v0.10.0-1",
            "v0.10.0-rc.2",
            "v0.10.0-rc.10",
            "v0.10.0",
            "v1.0.0",
        ];
        let versions: Vec<_> = order
            .iter()
            .map(|tag| Version::of_tag(tag).unwrap())
            .collect();
        assert!(versions.is_sorted());
    }
}
