use std::collections::BTreeSet;

use crate::release::sheet;
use crate::repository::Repository;
use crate::tests::invented::this_repository;

const LANGUAGES: [&str; 2] = ["en", "es"];
const PAGES: [&str; 6] = [
    "README.md",
    "backup.md",
    "install.md",
    "problems.md",
    "upgrade.md",
    "withdraw.md",
];

/// A page of the guide in each language.
fn both(name: &str) -> [String; 2] {
    LANGUAGES.map(|language| {
        let page = format!("docs/{language}/{name}");
        this_repository().read(&page).unwrap()
    })
}

/// The pieces that somebody copies, without the language of the example.
fn orders(page: &str) -> Vec<String> {
    let pieces = page.split("```").skip(1).step_by(2);
    pieces
        .map(|piece| piece.replace("language = \"es\"", "language = \"en\""))
        .collect()
}

#[test]
fn del_5_1_the_guide_gives_the_same_orders_in_both_languages() {
    for name in PAGES {
        let [english, spanish] = both(name);
        assert_eq!(orders(&english), orders(&spanish), "{name}");
        let titles = |page: &str| page.lines().filter(|line| line.starts_with('#')).count();
        assert_eq!(titles(&english), titles(&spanish), "{name}");
    }
}

/// The names of the systems and their column in the tables of places.
const PLACES: [&str; 3] = [
    "| `/usr/local/bin/nucifraga` | `/usr/local/bin/nucifraga` |",
    "| `/var/lib/nucifraga` | `/usr/local/var/lib/nucifraga` |",
    "| `/etc/nucifraga` | `/usr/local/etc/nucifraga` |",
];

#[test]
fn del_5_1_the_guide_takes_away_each_thing_that_it_put() {
    let repository = this_repository();
    for (installs, withdraws) in both("install.md").iter().zip(both("withdraw.md")) {
        for places in PLACES {
            assert!(
                installs.contains(places) && withdraws.contains(places),
                "{places}"
            );
        }
        // Each key of a place that the sheet names.
        let sheet = sheet::fixed(&repository).unwrap();
        let state = sheet["state"].as_array().unwrap().iter();
        let secrets = sheet["configuration"]["bindings"]["generated_secrets"].as_array();
        let keys = state.map(|one| &one["configuration_key"]);
        for key in keys.chain(secrets.unwrap().iter().map(|one| &one["key"])) {
            let key = format!("`{}`", key.as_str().unwrap());
            assert!(withdraws.contains(&key), "{key}");
        }
        // Each file that an order of the installation leaves outside those folders.
        for file in [
            "/etc/systemd/system/nucifraga.service",
            "/Library/LaunchDaemons/nucifraga.plist",
            "/usr/local/var/log/nucifraga",
            "ghcr.io/eribertocz/nucifraga:0.1.0",
        ] {
            assert!(
                installs.contains(file) && withdraws.contains(file),
                "{file}"
            );
        }
    }
}

#[test]
fn del_3_2_the_guide_says_how_to_upgrade_and_to_go_back_on_each_system() {
    for page in both("upgrade.md") {
        let parts: Vec<&str> = page.split("\n## ").collect();
        for (part, order) in [(parts[0], " check --config "), (parts[1], " restore ")] {
            // Linux, macOS, Windows and a container.
            let mut orders = orders(part);
            // Those that only bring the image are looked at apart.
            orders.retain(|one| !one.contains("docker pull ") && !one.contains("skopeo copy "));
            assert_eq!(orders.len(), 4, "{part}");
            assert!(orders.iter().all(|one| one.contains(order)), "{orders:#?}");
        }
    }
}

/// From the registry first, by the digest of the sheet, that Docker compares by itself: a name brings what the registry says.
/// Then from the file, which any storage of Docker reads with `skopeo`.
#[test]
fn del_1_3_the_guide_brings_the_image_in_a_way_that_any_docker_reads() {
    let looks = "test \"$(docker exec nucifraga /usr/local/bin/nucifraga version)\" = \"nucifraga 0.1.0\"\n  ";
    for (name, version, before) in [("install.md", "0.1.0", ""), ("upgrade.md", "0.1.1", looks)] {
        let image = format!("ghcr.io/eribertocz/nucifraga:{version}");
        let file = format!("nucifraga-{version}-linux-x86-64.oci.tar");
        for page in both(name) {
            let mut rest = page.as_str();
            for next in [
                format!("grep -A 1 image_digest nucifraga-{version}-release.json"),
                "\n  digest='image_digest'\n".to_owned(),
                "  docker pull \"ghcr.io/eribertocz/nucifraga@$digest\"\n".to_owned(),
                format!("  docker tag \"ghcr.io/eribertocz/nucifraga@$digest\" {image}\n"),
                // `skopeo` does not unpack it by itself with a normal account.
                format!(
                    "\n  mkdir nucifraga-image-{version}\n  tar -xf {file} -C nucifraga-image-{version}\n"
                ),
                format!(
                    "  skopeo copy oci:nucifraga-image-{version}:{version} docker-daemon:{image}\n"
                ),
                // Docker brings by itself an image that is not there, without comparing it.
                format!("set -ex\n  {before}docker image inspect --format ok {image}\n"),
                format!(
                    "docker run --rm --volume /etc/nucifraga-container:/etc/nucifraga:ro {image} check "
                ),
            ] {
                let found = rest.split_once(&next);
                rest = found.unwrap_or_else(|| panic!("{name}: {next}")).1;
            }
            for forbidden in [format!("docker pull {image}"), "oci-archive:".to_owned()] {
                assert!(!page.contains(&forbidden), "{name}: {forbidden}");
            }
            // Only one storage reads it with `docker load`, and it is said with how to know which one there is.
            assert!(orders(&page).iter().all(|one| !one.contains("docker load")));
        }
    }
    for page in both("install.md") {
        let load = page.lines().find(|line| line.contains("`docker load"));
        assert!(load.is_some_and(|line| line.contains("containerd")));
        assert!(page.contains("docker info --format '{{.DriverStatus}}'"));
        assert!(page.contains("`--dest-daemon-host \"$DOCKER_HOST\"`"));
    }
}

#[test]
fn del_3_4_the_guide_says_how_a_version_is_withdrawn() {
    for page in both("upgrade.md") {
        for place in ["/nucifraga/releases)", "/nucifraga/security/advisories)"] {
            assert!(page.contains(place), "{place}");
        }
    }
}

/// The notices are at the host, and nothing of the program names it.
#[test]
fn del_3_4_the_service_makes_no_connection_to_know_it() {
    let repository = this_repository();
    let code = repository.pages().unwrap().into_iter().filter(|page| {
        let of_tests = page.path.contains("/tests") || page.path.contains("/benches/");
        page.path.starts_with("crates/") && page.path.contains("/src/") && !of_tests
    });
    let mut read: usize = 0;
    for page in code {
        read += 1;
        assert!(!page.content.contains("github.com"), "{}", page.path);
        // The only one that goes out is `probe`, to the address where the service itself listens.
        let connects = page.content.contains("TcpStream::connect");
        assert!(!connects || page.path.ends_with("/ask.rs"), "{}", page.path);
    }
    assert!(read > 50);
}

#[test]
fn prf_1_8_the_guide_says_how_long_a_backup_takes_and_how_to_measure_a_disk() {
    for page in both("backup.md") {
        assert!(page.contains("1,000,000") || page.contains("1.000.000"));
        assert!(page.contains("perl -e") && page.contains("```powershell"));
    }
}

#[test]
fn del_1_4_the_guide_names_the_files_of_this_version() {
    let manifest: toml::Table = Repository::new(this_repository().root())
        .read_toml("Cargo.toml")
        .unwrap();
    let version = manifest["workspace"]["package"]["version"]
        .as_str()
        .unwrap();
    let named = |ending: &str| format!("nucifraga-{version}-{ending}");
    let archives = [
        "linux-arm64.tar.gz",
        "linux-x86-64.tar.gz",
        "macos-arm64.tar.gz",
        "macos-x86-64.tar.gz",
        "windows-x86-64.zip",
    ];
    let others = [
        "linux-x86-64.oci.tar",
        "linux-x86-64.tar.gz.sigstore.json",
        "release.json",
        "sha256sums.txt",
    ];
    let expected: BTreeSet<String> = archives
        .iter()
        .chain(&others)
        .map(|one| named(one))
        .collect();
    let begins = named("");
    for page in both("install.md") {
        // Whole, wherever they are: one that is written in another way is another name.
        let ends = |one: char| !(one.is_ascii_alphanumeric() || "-._".contains(one));
        let after = page.split(&begins).skip(1).map(|rest| {
            let ending = rest.split(ends).next().unwrap();
            named(ending.trim_end_matches('.'))
        });
        assert_eq!(after.collect::<BTreeSet<_>>(), expected);
    }
}

#[test]
fn del_5_1_every_order_of_the_guide_names_the_whole_path_of_the_program() {
    for name in PAGES {
        for page in both(name) {
            assert!(!page.contains("-u nucifraga nucifraga "), "{name}");
        }
    }
}

/// Without that copy, what is lost with the computer is also every backup that is outside it.
#[test]
fn del_5_1_the_guide_copies_outside_each_storage_key_that_it_makes() {
    for (name, folder) in [("install.md", "keys"), ("problems.md", "new-keys")] {
        for page in both(name) {
            let makes = format!(" keys new /etc/nucifraga/{folder}\n");
            let copies = format!("sudo cp /etc/nucifraga/{folder}/storage.key ");
            let after = page.split_once(&makes).unwrap().1;
            assert!(after.contains(&copies), "{name}: {copies}");
        }
    }
}

/// It takes the place of the `[server]` that there is: with two, the file is not valid.
#[test]
fn del_5_1_the_guide_leaves_the_certificate_to_the_account_that_reads_it() {
    for page in both("install.md") {
        let orders = orders(&page);
        let mut files = orders.iter().filter_map(|one| one.strip_prefix("toml\n"));
        let (whole, server) = (files.next().unwrap(), files.next().unwrap());
        assert!(toml::from_str::<toml::Table>(&format!("{whole}\n{server}")).is_err());
        let mut whole: toml::Table = toml::from_str(whole).unwrap();
        let server: toml::Table = toml::from_str(server).unwrap();
        whole.extend(server);
        for key in ["tls_certificate", "tls_key"] {
            let path = whole["server"][key].as_str().unwrap();
            for order in ["chown nucifraga:nucifraga ", "chmod 600 "] {
                let gives = |line: &str| line.contains(order) && line.contains(path);
                let given = orders.iter().any(|one| one.lines().any(gives));
                assert!(given, "{order}{path}");
            }
        }
    }
}

/// The backup opens with the key of then, and what `--undo` brings back, with the one of now.
#[test]
fn del_5_1_the_guide_says_how_to_restore_a_backup_from_before_a_change_of_key() {
    let old = "--config /etc/nucifraga/before-change.toml";
    let anchors = [
        "problems.md#a-backup-from-before-a-change-of-key",
        "problems.md#una-copia-de-antes-de-un-cambio-de-clave",
    ];
    for page in both("problems.md") {
        let mut rest = page.as_str();
        for next in [
            "> /etc/nucifraga/before-change.toml'\n".to_owned(),
            format!(" restore /mnt/backups/2027-01-15 --to /var/tmp/rehearsal {old}\n"),
            format!(" restore /mnt/backups/2027-01-15 {old}\n"),
            format!(" keys change /etc/nucifraga/new-keys/storage.key {old}\n"),
            " restore --undo --config /etc/nucifraga/nucifraga.toml".to_owned(),
        ] {
            let found = rest.split_once(&next);
            rest = found.unwrap_or_else(|| panic!("{next}")).1;
        }
        for forbidden in ["--undo", "--keep"] {
            assert!(!page.contains(&format!("{forbidden} {old}")));
        }
    }
    for (page, anchor) in both("backup.md").iter().zip(anchors) {
        assert_eq!(page.matches(anchor).count(), 2, "{anchor}");
    }
}
