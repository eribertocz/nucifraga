use std::process::Command;

use super::check_downloads;
use crate::finding::Finding;
use crate::process;
use crate::tests::invented::{Invented, assert_one, page, this_repository, told};

const CI: &str = ".github/workflows/ci.yml";
const TOOLCHAIN: &str = "[toolchain]\nchannel = \"1.2.3\"\ncomponents = [\"clippy\"]\n";
const PLATFORMS: [&str; 5] = [
    "linux-arm64",
    "linux-x86-64",
    "macos-arm64",
    "macos-x86-64",
    "windows-x86-64",
];

const WORKFLOW: &str = "\
jobs:
  one:
    runs-on: ${{ matrix.system }}
    strategy:
      matrix:
        system: [ubuntu-24.04, windows-2025]
    steps:
      - uses: actions/checkout@a
      - run: python3 xtask/downloads.py compiler
      - run: cargo xtask check
      - if: runner.os == 'Linux'
        run: python3 xtask/downloads.py tool
      - run: echo done
";

fn download(name: &str, asked: &str, platforms: &[&str]) -> String {
    let mut text = format!(
        "[[download]]\nname = \"{name}\"\nversion = \"1.2.3\"\nfor = \"{asked}\"\nsource = \"One\"\nday = 2026-12-31\n"
    );
    for platform in platforms {
        text.push_str(&format!(
            "[download.files.{platform}]\naddress = \"https://example.com/{name}-1.2.3\"\nsha256 = \"{}\"\n",
            "a".repeat(64)
        ));
    }
    text
}

fn list() -> String {
    let compiler = ["cargo", "rust-std", "rustc", "clippy-preview"];
    let mut text: String = compiler
        .iter()
        .map(|name| download(name, "compiler", &PLATFORMS))
        .collect();
    text.push_str(&download("tool", "tool", &["linux-x86-64"]));
    text
}

fn found(workflow: &str, list: &str) -> Vec<Finding> {
    check_downloads(&[
        page(CI, workflow),
        page("architecture/downloads.toml", list),
        page("rust-toolchain.toml", TOOLCHAIN),
    ])
}

/// What is found after changing one thing of a good workflow.
fn after(from: &str, to: &str) -> Vec<Finding> {
    assert!(WORKFLOW.contains(from), "{from}");
    found(&WORKFLOW.replace(from, to), &list())
}

/// What is found with this command in the place of a good one.
fn with(command: &str) -> Vec<Finding> {
    after(
        "run: echo done\n",
        &format!("run: |\n          {command}\n"),
    )
}

#[test]
fn tec_3_7_the_workflows_of_this_repository_download_only_what_is_in_the_list() {
    let pages = this_repository().pages().unwrap();
    assert_eq!(told(&check_downloads(&pages)), [""; 0]);
    assert_eq!(told(&found(WORKFLOW, &list())), [""; 0]);
}

#[test]
fn tec_3_7_a_package_of_python_outside_the_list_is_refused() {
    let command = "python3 -m pip install --quiet jsonschema==4.26.0";
    assert_one(&with(command), &["TEC-3.7", "ci.yml, one", command]);
}

#[test]
fn tec_3_7_a_program_that_cargo_brings_outside_the_list_is_refused() {
    for command in [
        "cargo install --locked cargo-deny@0.22.3",
        "cargo +nightly xtask check",
    ] {
        assert_one(&with(command), &["TEC-3.7", "one", command]);
    }
}

#[test]
fn tec_3_7_a_part_of_the_compiler_outside_the_list_is_refused() {
    for command in [
        "rustup target add x86_64-unknown-linux-musl",
        "rustup toolchain install stable",
    ] {
        assert_one(&with(command), &["TEC-3.7", "one", command]);
    }
}

/// Without it, `cargo` brings by itself the compiler of `rust-toolchain.toml`.
#[test]
fn tec_3_7_the_compiler_does_not_run_before_it_is_compared() {
    let brings = "      - run: python3 xtask/downloads.py compiler\n";
    let words = ["TEC-3.7", "one", "`cargo xtask check`", "before"];
    assert_one(&after(brings, ""), &words);
    let sometimes = brings.replace("- run", "- if: runner.os == 'Linux'\n        run");
    assert_one(&after(brings, &sometimes), &words);
    let checks = "      - run: cargo xtask check\n";
    assert_one(
        &after(&format!("{brings}{checks}"), &format!("{checks}{brings}")),
        &words,
    );
}

/// With one of them, `cargo` brings by itself another compiler, or the same one from another place.
#[test]
fn tec_3_7_a_command_does_not_choose_another_compiler() {
    for command in [
        "RUSTUP_TOOLCHAIN=nightly cargo xtask check text",
        "A=1 RUSTUP_DIST_SERVER=https://example.com cargo xtask check text",
        "echo RUSTUP_TOOLCHAIN=nightly >> \"$GITHUB_ENV\"",
    ] {
        assert_one(&with(command), &["TEC-3.7", "one", "`RUSTUP_"]);
    }
}

#[test]
fn tec_3_7_an_environment_does_not_choose_another_compiler() {
    for name in ["RUSTUP_TOOLCHAIN", "RUSTUP_DIST_SERVER", "rustup_toolchain"] {
        let words = ["TEC-3.7", "ci.yml", &format!("`{name}`")];
        let step = format!("run: echo done\n        env:\n          {name}: nightly\n");
        assert_one(&after("run: echo done\n", &step), &words);
        let job = format!("    env:\n      {name}: nightly\n    steps:\n");
        assert_one(&after("    steps:\n", &job), &words);
        let workflow = format!("env:\n  {name}: nightly\njobs:\n");
        assert_one(&after("jobs:\n", &workflow), &words);
    }
    let other = "run: echo done\n        env:\n          CARGO_TERM_COLOR: never\n";
    assert!(after("run: echo done\n", other).is_empty());
}

#[test]
fn tec_3_7_a_file_of_a_release_outside_the_list_is_refused() {
    let command = "gh release download v0.2.3 --repo a/b";
    assert_one(&with(command), &["TEC-3.7", "one", command]);
}

#[test]
fn tec_3_7_only_one_package_of_the_system_is_an_exception() {
    let good = "sudo apt-get install --yes --quiet --no-install-recommends musl-tools";
    assert!(with(good).is_empty());
    let others = [
        good.replace("musl-tools", "jq"),
        format!("{good} jq"),
        "brew install jq".to_owned(),
        "choco install jq".to_owned(),
    ];
    for command in others {
        assert_one(&with(&command), &["TEC-3.7", "one", &command]);
    }
}

#[test]
fn tec_3_7_an_action_or_an_image_that_brings_another_thing_is_refused() {
    let action = after("actions/checkout@a", "actions/setup-node@a");
    assert_one(&action, &["TEC-3.7", "one", "actions/setup-node"]);
    for brings in [
        "container: a@sha256:b",
        "services:\n      a:\n        image: b",
        "uses: a/b/c.yml@d",
    ] {
        let key = brings.split_once(':').unwrap().0;
        let steps = format!("    {brings}\n    steps:\n");
        let findings = after("    steps:\n", &steps);
        assert_one(&findings, &["TEC-3.7", "one", &format!("`{key}`")]);
    }
}

/// Any command that is not known, wherever it is.
#[test]
fn tec_3_7_a_download_is_seen_inside_another_command() {
    for command in [
        "echo a; curl b",
        "echo a | sh b",
        "echo a && npx b",
        "if [ -n \"$A\" ]; then go b; fi",
        "a=$(wget b)",
        "A=1 curl b",
        "{ curl b; }",
        "\"curl\" b",
        "echo a \\; b\n          c\\\n          url b",
        "echo a # b\n          curl b",
    ] {
        assert_one(&with(command), &["TEC-3.7", "one", "may bring"]);
    }
    for command in ["echo \"$(curl b)\"", "echo `curl b`", "echo 'a", "cat << a"] {
        assert_one(&with(command), &["TEC-3.7", "one"]);
    }
}

#[test]
fn tec_3_7_what_brings_nothing_passes() {
    for command in [
        "echo 'curl a' # curl a",
        "echo a > b.txt 2>&1",
        "case \"$A\" in\n          \"curl a\") ;;\n          *) exit 1 ;;\n          esac",
        "a=$(gh issue list --jq '.[0] // empty')",
        "skopeo login a --password-stdin <<< \"$KEY\"",
    ] {
        assert_eq!(told(&with(command)), [""; 0], "{command}");
    }
}

#[test]
fn tec_3_7_what_is_asked_for_is_in_the_list_for_each_machine() {
    let asks = "xtask/downloads.py tool";
    assert_one(
        &after(asks, "xtask/downloads.py other"),
        &["TEC-3.7", "one", "`other` is not in the list"],
    );
    let everywhere = after(
        "      - if: runner.os == 'Linux'\n        run",
        "      - run",
    );
    assert_one(&everywhere, &["TEC-3.7", "`tool`", "`windows-2025`"]);
    assert_one(
        &after("[ubuntu-24.04, ", "[macos-26, ubuntu-24.04, "),
        &["TEC-3.7", "`macos-26`", "no platform"],
    );
}

#[test]
fn tec_3_7_a_list_without_one_of_its_fields_is_refused() {
    let list = list();
    for field in [
        "name", "version", "for", "source", "day", "address", "sha256",
    ] {
        let begins = format!("{field} = ");
        let line = list.lines().find(|line| line.starts_with(&begins));
        let without = list.replacen(&format!("{}\n", line.unwrap()), "", 1);
        assert_one(
            &found(WORKFLOW, &without),
            &["TEC-3.7", "downloads.toml", &format!("`{field}`")],
        );
    }
    for empty in ["for = \"tool\"", "source = \"One\""] {
        let field = empty.split_once(' ').unwrap().0;
        let without = list.replacen(empty, &format!("{field} = \" \""), 1);
        let findings = told(&found(WORKFLOW, &without));
        let wanted = format!("empty `{field}`");
        assert!(findings.iter().any(|one| one.contains(&wanted)));
    }
    for (from, to) in [
        ("a".repeat(64), "a".repeat(63)),
        ("a".repeat(64), "A".repeat(64)),
        ("https://".to_owned(), "http://".to_owned()),
        ("cargo-1.2.3".to_owned(), "cargo-1.2.4".to_owned()),
        ("2026-12-31".to_owned(), "10:00:00".to_owned()),
    ] {
        let findings = found(WORKFLOW, &list.replacen(&from, &to, 1));
        assert_one(&findings, &["TEC-3.7", "downloads.toml"]);
    }
    assert_one(&found(WORKFLOW, ""), &["TEC-3.7", "`download`"]);
}

#[test]
fn tec_3_7_the_list_has_the_compiler_of_this_repository_whole() {
    let without = list().replacen("[download.files.macos-arm64]", "[download.files.any]", 1);
    assert!(found(WORKFLOW, &without).is_empty());
    let without = list().replacen("name = \"clippy-preview\"", "name = \"rustfmt\"", 1);
    let findings = told(&found(WORKFLOW, &without));
    assert_eq!(findings.len(), PLATFORMS.len(), "{findings:#?}");
    assert!(findings.iter().all(|one| one.contains("`clippy` 1.2.3")));
}

/// The program itself, with a file of this computer in the place of the one of the network.
#[test]
fn tec_3_7_one_digit_changed_stops_before_opening_it() {
    // `sha256sum` of the three letters `abc`, as FIPS 180-2 publishes it.
    let good = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let program = this_repository().read("xtask/downloads.py").unwrap();
    let bring = |digest: &str| {
        let invented = Invented::new(&[("xtask/downloads.py", &program), ("kept", "abc")]);
        let root = invented.repository.root();
        let kept = root.join("kept").to_string_lossy().replace('\\', "/");
        let address = format!("file:///{}", kept.trim_start_matches('/'));
        let list = format!(
            "[[download]]\nname = \"a\"\nversion = \"1\"\nfor = \"ornis-delivery\"\n[download.files.any]\naddress = \"{address}\"\nsha256 = \"{digest}\"\n"
        );
        invented.write(&[("architecture/downloads.toml", &list)]);
        let mut python = Command::new(if cfg!(windows) { "python" } else { "python3" });
        python.current_dir(root).env("PYTHONDONTWRITEBYTECODE", "1");
        python.args(["xtask/downloads.py", "ornis-delivery"]);
        let ended = process::run(&mut python).unwrap();
        // It is not an archive, so opening it fails too, but only after making its folder.
        assert!(!ended.success);
        (ended.everything(), root.join("checker").exists())
    };
    let (told, opened) = bring(good);
    assert!(told.contains("is the one kept") && opened, "{told}");
    let (told, opened) = bring(&good.replacen("ba78", "ba79", 1));
    assert!(told.contains(good) && told.contains("a 1"), "{told}");
    assert!(!opened, "{told}");
}
