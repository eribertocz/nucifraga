use std::fs;
use std::time::{Duration, UNIX_EPOCH};

use super::advisories::VERSION;
use super::{
    Day, Index, Lock, Manifest, check_abandoned, check_ages, check_exact, check_hashes,
    check_notices, check_own_work, check_single_crate, compare_libraries, write_notices,
};
use crate::architecture::{Member, read_members};
use crate::finding::Finding;
use crate::tests::invented::{Invented, assert_one, this_repository, told};

const TECHNOLOGY: &str = "\
## TEC-2 Libraries of the service

| Library | Version | Used for | Discarded |
|---|---|---|---|
| hyper, hyper-util | 1.13.1, 0.1.22 | HTTP client | other |
| libm | the one fixed in 0.4 | Statistics | other |

Only for tests: proptest 1.12.0, loom 0.7.3.

## TEC-4 Dependencies

- **TEC-4.5.** Those of one person:

| Library | Way out |
|---|---|
| hyper-util (of one) | Another one |
";

fn manifest(libraries: &str) -> Manifest {
    toml::from_str(&format!("[workspace.dependencies]\n{libraries}")).unwrap()
}

/// The crates of an invented workspace, with what each one depends on.
fn members(crates: &[(&str, &str)]) -> Vec<Member> {
    let invented = Invented::new(&[(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n",
    )]);
    for (name, dependencies) in crates {
        invented.write(&[
            (
                &format!("crates/{name}/Cargo.toml"),
                &format!("[package]\nname = \"{name}\"\n{dependencies}"),
            ),
            (&format!("crates/{name}/src/lib.rs"), ""),
        ]);
    }
    read_members(&invented.repository).unwrap()
}

/// What a change that makes everything has to correct.
fn check_closed_list(technology: &str, now: &Manifest, members: &[Member]) -> Vec<Finding> {
    let files: Vec<String> = members.iter().map(Member::manifest).collect();
    let differences = compare_libraries(technology, now, None, members, &files);
    assert!(differences.iter().all(|one| one.touched));
    differences.into_iter().map(|one| one.finding).collect()
}

#[test]
fn tec_2_1_only_the_change_that_touches_a_library_answers_for_its_difference() {
    let touched = |now: &str, before: &str| {
        let differences = compare_libraries(
            TECHNOLOGY,
            &manifest(now),
            Some(&manifest(before)),
            &[],
            &[],
        );
        differences
            .into_iter()
            .map(|one| one.touched)
            .collect::<Vec<_>>()
    };
    let (old, other) = ("hyper = \"=1.13.0\"", "hyper = \"=1.12.0\"");
    assert_eq!(touched(old, old), [false]);
    assert_eq!(touched(old, other), [true]);
    assert_eq!(touched(old, ""), [true]);
    assert!(touched("hyper = \"=1.13.1\"", old).is_empty());
    let uses = members(&[("nucifraga-a", "[dependencies]\nloom = \"=0.7.3\"")]);
    let of_crate = |files: &[String]| {
        compare_libraries(TECHNOLOGY, &manifest(""), None, &uses, files)[0].touched
    };
    assert!(!of_crate(&["docs/a.md".to_owned()]));
    assert!(of_crate(&["crates/nucifraga-a/Cargo.toml".to_owned()]));
}

#[test]
fn tec_4_1_a_library_out_of_the_closed_list_is_refused() {
    let good = manifest(
        "hyper = \"=1.13.1\"\nhyper-util = { version = \"=0.1.22\" }\nlibm = \"=0.2.1\"\nloom = \"=0.7.3\"",
    );
    assert_eq!(told(&check_closed_list(TECHNOLOGY, &good, &[])), [""; 0]);
    let strange = manifest("reqwest = \"=1.0.0\"");
    assert_one(
        &check_closed_list(TECHNOLOGY, &strange, &[]),
        &["TEC-4.1", "reqwest"],
    );
    let direct = members(&[("nucifraga-a", "[dependencies]\nreqwest = \"=1.0.0\"")]);
    assert_one(
        &check_closed_list(TECHNOLOGY, &manifest(""), &direct),
        &["TEC-4.1", "nucifraga-a", "reqwest"],
    );
}

#[test]
fn tec_4_1_a_library_of_tests_is_only_for_tests() {
    let product = members(&[("nucifraga-a", "[dependencies]\nloom = \"=0.7.3\"")]);
    assert_one(
        &check_closed_list(TECHNOLOGY, &manifest(""), &product),
        &["TEC-4.1", "loom", "only for tests"],
    );
    let tests = members(&[("nucifraga-a", "[dev-dependencies]\nloom = \"=0.7.3\"")]);
    assert!(check_closed_list(TECHNOLOGY, &manifest(""), &tests).is_empty());
}

#[test]
fn tec_2_1_another_version_than_that_of_the_specification_is_refused() {
    let other = manifest("hyper-util = \"=0.1.21\"");
    assert_one(
        &check_closed_list(TECHNOLOGY, &other, &[]),
        &["TEC-2.1", "hyper-util", "0.1.21", "0.1.22"],
    );
}

/// The build itself is `cargo xtask check libraries`, which the CI runs on the five platforms.
#[test]
fn tec_2_1_one_crate_builds_every_library_of_the_file() {
    let this = this_repository();
    let members = read_members(&this).unwrap();
    let all = members
        .iter()
        .find(|one| one.name == "nucifraga-libraries")
        .unwrap();
    let manifest = Manifest::read(&this).unwrap();
    let mut fixed: Vec<&str> = manifest.libraries().map(|(name, _)| name).collect();
    let mut built: Vec<&str> = all
        .dependencies
        .iter()
        .map(|one| one.name.as_str())
        .collect();
    fixed.sort_unstable();
    built.sort_unstable();
    assert_eq!(fixed, built);
    let ci = this.read(".github/workflows/ci.yml").unwrap();
    assert!(ci.contains("cargo xtask check lints tests libraries"));
}

#[test]
fn tec_2_2_the_table_admits_no_library_that_does_what_is_written_by_us() {
    assert!(check_own_work(TECHNOLOGY).is_empty());
    let with = TECHNOLOGY.replace("| libm |", "| object_store | 1.0.0 | a | b |\n| libm |");
    assert_one(&check_own_work(&with), &["TEC-2.2", "`object_store`"]);
}

#[test]
fn tec_4_2_a_version_that_is_not_exact_is_refused() {
    assert_one(
        &check_exact(&manifest("hyper = \"1.13.1\""), &[]),
        &["TEC-4.2", "Cargo.toml, hyper"],
    );
    let loose = members(&[("nucifraga-a", "[dependencies]\nhyper = \"1\"")]);
    assert_one(
        &check_exact(&manifest(""), &loose),
        &["TEC-4.2", "crates/nucifraga-a/Cargo.toml, hyper"],
    );
    let exact = members(&[("nucifraga-a", "[dependencies]\nhyper = \"=1.13.1\"")]);
    assert!(check_exact(&manifest("hyper = \"=1.13.1\""), &exact).is_empty());
}

/// Its answer would depend on the computer: `tz-system` and `tzdb-zoneinfo` read the files of the system.
#[test]
fn arc_2_2_the_time_zones_come_only_from_the_program() {
    let manifest: toml::Table = this_repository()
        .read("Cargo.toml")
        .unwrap()
        .parse()
        .unwrap();
    let jiff = &manifest["workspace"]["dependencies"]["jiff"];
    assert_eq!(jiff["default-features"].as_bool(), Some(false));
    let features: Vec<_> = jiff["features"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(toml::Value::as_str)
        .collect();
    assert_eq!(features, ["std", "tzdb-bundle-always"]);
}

fn lock(rest: &str) -> Lock {
    toml::from_str(&format!(
        "[[package]]\nname = \"abcd\"\nversion = \"1.0.0\"\n{rest}"
    ))
    .unwrap()
}

const REGISTRY: &str = "source = \"registry+https://github.com/rust-lang/crates.io-index\"";

#[test]
fn tec_4_2_a_version_without_its_hash_is_refused() {
    let check = |rest: &str| check_hashes(&lock(rest), &[]);
    assert_one(&check(REGISTRY), &["TEC-4.2", "abcd 1.0.0", "no hash"]);
    assert!(check(&format!("{REGISTRY}\nchecksum = \"a\"")).is_empty());
    let git = "source = \"git+https://example.com/a#b\"";
    assert_one(&check(git), &["TEC-4.2", "abcd 1.0.0", "crates.io"]);
}

#[test]
fn tec_4_2_what_has_no_source_is_a_crate_of_this_repository() {
    assert_one(
        &check_hashes(&lock(""), &[]),
        &["TEC-4.2", "abcd 1.0.0", "no source"],
    );
    assert!(check_hashes(&lock(""), &members(&[("abcd", "")])).is_empty());
}

/// An index with one library, `abcd`, and these versions with their days.
fn index(invented: &Invented, versions: &[(&str, &str)]) -> Index {
    let mut content = b"\x03\x02\0etag: \"a\"\0".to_vec();
    for (version, day) in versions {
        content.extend(format!("{version}\0{{\"name\":\"abcd\",\"vers\":\"{version}\",\"pubtime\":\"{day}T10:00:00Z\"}}\0").bytes());
    }
    let folder = invented.repository.root().join("index");
    fs::create_dir_all(folder.join("ab/cd")).unwrap();
    fs::write(folder.join("ab/cd/abcd"), content).unwrap();
    Index::new(folder)
}

fn day(text: &str) -> Day {
    Day::read(text).unwrap()
}

#[test]
fn tec_4_2_a_version_of_less_than_7_days_waits_except_a_security_fix() {
    let invented = Invented::new(&[]);
    let index = index(&invented, &[("1.0.0", "2026-12-10")]);
    let locked = lock(REGISTRY);
    let none = manifest("");
    let ages = |manifest: &Manifest, today: &str| {
        check_ages(&locked, manifest, &index, day(today)).unwrap()
    };
    assert_one(
        &ages(&none, "2026-12-16"),
        &["TEC-4.2", "abcd 1.0.0", "6 days"],
    );
    assert!(ages(&none, "2026-12-17").is_empty());

    let fix = |version: &str, notice: &str| -> Manifest {
        let text = format!(
            "[[workspace.metadata.security-fix]]\nlibrary = \"abcd\"\nversion = \"{version}\"\nnotice = \"{notice}\""
        );
        toml::from_str(&text).unwrap()
    };
    assert!(ages(&fix("1.0.0", "RUSTSEC-2026-0001"), "2026-12-16").is_empty());
    assert_one(
        &ages(&fix("1.0.1", "RUSTSEC-2026-0001"), "2026-12-16"),
        &["6 days"],
    );
    assert_one(
        &ages(&fix("1.0.0", ""), "2026-12-16"),
        &["TEC-4.2", "without its notice"],
    );
}

#[test]
fn tec_4_2_an_age_that_is_not_known_is_not_taken_as_good() {
    let invented = Invented::new(&[]);
    let locked = lock(REGISTRY);
    let today = day("2026-12-24");
    let other = index(&invented, &[("2.0.0", "2026-01-01")]);
    assert_one(
        &check_ages(&locked, &manifest(""), &other, today).unwrap(),
        &["does not say when"],
    );
    let empty = Index::new(invented.repository.root().join("nothing"));
    assert!(check_ages(&locked, &manifest(""), &empty, today).is_err());
}

#[test]
fn tec_4_5_a_library_without_versions_in_a_year_is_named() {
    let invented = Invented::new(&[]);
    let index = index(
        &invented,
        &[("1.0.0", "2025-12-24"), ("0.9.0", "2025-01-01")],
    );
    let direct = manifest("abcd = \"=1.0.0\"");
    assert!(
        check_abandoned(&direct, &index, day("2026-12-24"))
            .unwrap()
            .is_empty()
    );
    assert_one(
        &check_abandoned(&direct, &index, day("2026-12-25")).unwrap(),
        &["TEC-4.5", "abcd", "366 days"],
    );
}

#[test]
fn tec_4_5_one_that_depends_on_one_person_is_used_in_a_single_crate() {
    let uses = "[dependencies]\nhyper-util = \"=0.1.22\"";
    let one = members(&[("nucifraga-a", uses), ("nucifraga-b", "")]);
    assert!(check_single_crate(TECHNOLOGY, &one).is_empty());
    let two = members(&[("nucifraga-a", uses), ("nucifraga-b", uses)]);
    assert_one(
        &check_single_crate(TECHNOLOGY, &two),
        &["TEC-4.5", "hyper-util", "nucifraga-a, nucifraga-b"],
    );
}

#[test]
fn a_day_is_counted_by_the_calendar() {
    assert_eq!(day("1970-01-01"), Day::of(UNIX_EPOCH));
    for (text, seconds) in [
        ("2000-02-29", 951_782_400),
        ("2000-03-01", 951_868_800),
        ("2026-12-24", 1_798_070_400),
    ] {
        assert_eq!(
            day(text),
            Day::of(UNIX_EPOCH + Duration::from_secs(seconds)),
            "{text}"
        );
    }
    assert_eq!(Day::read("yesterday"), None);
}

/// Invented notices about two libraries that Cargo has already here, in a workspace that uses them. `cargo deny` is
/// only where the CI runs that check.
#[cfg(target_os = "linux")]
mod with_cargo_deny {
    use super::super::advisories::{command, judge};
    use crate::tests::invented::{Invented, this_repository, told};

    /// `cargo deny` asks for an address with a domain, and git is told that it is a folder of here.
    const ADDRESS: &str = "https://notices.example/base";

    fn notice(library: &str, number: u8, kind: &str) -> String {
        format!(
            "```toml\n[advisory]\nid = \"RUSTSEC-2026-000{number}\"\npackage = \"{library}\"\ndate = \"2026-01-01\"\n{kind}\n[versions]\npatched = []\n```\n\n# Invented\n\nInvented.\n"
        )
    }

    /// The findings of a workspace that uses `serde_json`, with these notices and these licenses.
    fn check(notices: &[(&str, &str)], license: &str) -> Vec<String> {
        let invented = Invented::new(&[
            (
                "Cargo.toml",
                "[package]\nname = \"invented\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\n[dependencies]\nserde_json = \"=1.0.157\"\n",
            ),
            ("src/lib.rs", ""),
            ("Cargo.lock", &this_repository().read("Cargo.lock").unwrap()),
        ]);
        let base = Invented::new(&[(
            "crates/unused/RUSTSEC-2026-0009.md",
            &notice("unused", 9, ""),
        )]);
        for (number, (library, kind)) in (1..).zip(notices) {
            let path = format!("crates/{library}/RUSTSEC-2026-000{number}.md");
            base.write(&[(&path, &notice(library, number, kind))]);
        }
        base.commit("feat: notices");
        let folder = invented.repository.root().join("target/notices");
        let deny = this_repository().read("deny.toml").unwrap();
        let deny = deny.replace(
            "[advisories]\n",
            &format!(
                "[advisories]\ndb-urls = [\"{ADDRESS}\"]\ndb-path = \"{}\"\n",
                folder.display()
            ),
        );
        invented.write(&[("deny.toml", &deny.replace("\"MIT\",\n", license))]);
        crate::process::read(crate::process::cargo(invented.repository.root()).args([
            "metadata",
            "--offline",
            "--format-version=1",
        ]))
        .unwrap();
        let mut deny = command(&invented.repository);
        let base = format!("url.file://{}.insteadOf", base.repository.root().display());
        deny.env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", base)
            .env("GIT_CONFIG_VALUE_0", ADDRESS);
        told(&judge(&mut deny).unwrap())
    }

    #[test]
    fn tec_4_5_a_library_with_a_notice_is_refused_by_its_name() {
        assert_eq!(check(&[], "\"MIT\",\n"), [""; 0]);
        let found = check(
            &[("itoa", "informational = \"unmaintained\""), ("memchr", "")],
            "\"MIT\",\n",
        );
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].contains("itoa") && found[0].contains("unmaintained"),
            "{found:?}"
        );
        assert!(
            found[1].contains("memchr") && found[1].contains("vulnerability"),
            "{found:?}"
        );
        assert!(found.iter().all(|one| one.ends_with("(TEC-4.5)")));
    }

    #[test]
    fn tec_4_3_a_library_with_another_license_is_refused() {
        let found = check(&[], "");
        assert!(
            found
                .iter()
                .any(|one| one.contains("TEC-4.3") && one.contains("zmij")),
            "{found:?}"
        );
    }
}

#[test]
fn eng_2_2_the_notices_are_those_of_what_is_delivered() {
    let invented = Invented::new(&[
        (
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\", \"tools/*\", \"verify\"]\n",
        ),
        (
            "verify/Cargo.toml",
            "[package]\nname = \"nucifraga-verify\"\nversion = \"0.1.0\"\n[dependencies]\nmemchr = \"*\"",
        ),
        ("verify/src/lib.rs", ""),
        (
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dependencies]\nitoa = \"*\"\n[dev-dependencies]\nserde_json = \"*\"",
        ),
        ("crates/a/src/lib.rs", ""),
        (
            "tools/b/Cargo.toml",
            "[package]\nname = \"b\"\nversion = \"0.1.0\"\n[dependencies]\nserde = \"*\"",
        ),
        ("tools/b/src/lib.rs", ""),
        ("Cargo.lock", &this_repository().read("Cargo.lock").unwrap()),
        ("NOTICES", ""),
    ]);
    let repository = &invented.repository;
    crate::process::read(crate::process::cargo(repository.root()).args([
        "metadata",
        "--offline",
        "--format-version=1",
    ]))
    .unwrap();
    assert!(
        check_notices(repository)
            .unwrap()
            .unwrap()
            .to_string()
            .starts_with("NOTICES: ")
    );
    write_notices(repository).unwrap();
    assert!(check_notices(repository).unwrap().is_none());
    let notices = repository.read("NOTICES").unwrap();
    assert!(
        notices.contains("\n- itoa ")
            && notices.contains("\n- memchr ")
            && !notices.contains("serde"),
        "{notices}"
    );
}

#[test]
fn arc_2_3_a_library_of_tests_that_depends_on_one_person_stays_in_one_crate() {
    let uses = "[dev-dependencies]\nhyper-util = \"=0.1.22\"";
    let two = members(&[("nucifraga-a", uses), ("nucifraga-b", uses)]);
    assert_one(
        &check_single_crate(TECHNOLOGY, &two),
        &["TEC-4.5", "hyper-util", "nucifraga-a, nucifraga-b"],
    );
    let other = "[dev-dependencies]\nproptest = \"=1.12.0\"";
    let two = members(&[("nucifraga-a", other), ("nucifraga-b", other)]);
    assert!(check_single_crate(TECHNOLOGY, &two).is_empty());
}

#[test]
fn tec_4_3_the_list_is_that_of_the_specification() {
    let deny: toml::Table = this_repository()
        .read("deny.toml")
        .unwrap()
        .parse()
        .unwrap();
    let allowed: Vec<_> = deny["licenses"]["allow"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(toml::Value::as_str)
        .collect();
    assert_eq!(
        allowed,
        [
            "Apache-2.0",
            "BSD-2-Clause",
            "BSD-3-Clause",
            "CC0-1.0",
            "ISC",
            "MIT",
            "Unicode-3.0",
            "Zlib"
        ]
    );
}

#[test]
fn the_version_that_a_person_installs_is_the_one_of_the_ci() {
    let repository = this_repository();
    let ci = repository.read(".github/workflows/ci.yml").unwrap();
    assert!(ci.contains("python3 xtask/downloads.py cargo-deny"));
    let list = repository.read("architecture/downloads.toml").unwrap();
    let wanted = format!("name = \"cargo-deny\"\nversion = \"{VERSION}\"\n");
    assert!(list.contains(&wanted));
}
