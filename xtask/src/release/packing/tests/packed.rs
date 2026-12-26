//! The files of an invented version, packed as those of a real one.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::process;
use crate::release::files::{empty, names, read};
use crate::release::packing::tools::sha256;
use crate::release::packing::{assembly, components, image_list, names as file_names};
use crate::release::platforms::{PLATFORMS, Platform, System};
use crate::release::{Release, comparison, sheet};
use crate::repository::Repository;
use crate::tests::invented::this_repository;

const PROGRAM: &str = "invented program";

/// A version packed from invented programs, in a folder of its own that goes away with the test.
struct Packed {
    root: PathBuf,
    release: PathBuf,
}

impl Packed {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("nucifraga-{name}-{}", std::process::id()));
        let builds = empty(&root).unwrap().join("builds");
        for platform in &PLATFORMS {
            let folder = builds.join(platform.name);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join(platform.program()), PROGRAM).unwrap();
            fs::write(
                folder.join(comparison::FILE),
                format!("{}\n", platform.name),
            )
            .unwrap();
        }
        let packed = Self {
            release: root.join("release"),
            root,
        };
        packed.pack(&packed.release);
        packed
    }

    fn pack(&self, to: &Path) {
        let work = self.root.join("work");
        let builds = self.root.join("builds");
        assembly::assemble(
            &this_repository(),
            &version(),
            1_700_000_000,
            &builds,
            &work,
            to,
        )
        .unwrap();
    }

    fn json(&self, name: &str) -> Value {
        serde_json::from_slice(&read(&self.release.join(name)).unwrap()).unwrap()
    }

    fn sheet(&self) -> Value {
        self.json(&sheet::name("0.1.0"))
    }

    /// Unpacks a file into a new folder.
    fn unpack(&self, file: &Path, folder: &str) -> PathBuf {
        let folder = empty(&self.root.join(folder)).unwrap();
        let mut unpack = if file.extension().is_some_and(|ending| ending == "zip") {
            let mut unzip = Command::new("unzip");
            unzip.arg("-q").arg(file).arg("-d").arg(&folder);
            unzip
        } else {
            let mut tar = Command::new("tar");
            tar.arg("--extract").arg("--file").arg(file);
            tar.arg("--directory").arg(&folder);
            tar
        };
        process::read(&mut unpack).unwrap();
        folder
    }

    /// The layer of an image, as a list of `tar`, and its configuration.
    fn image(&self, architecture: &str) -> (Vec<String>, Value, PathBuf) {
        let name = format!("nucifraga-0.1.0-linux-{architecture}.oci.tar");
        let layout = self.unpack(&self.release.join(name), "layout");
        let blob = |digest: &Value| {
            let digest = digest.as_str().unwrap().strip_prefix("sha256:").unwrap();
            let path = layout.join("blobs/sha256").join(digest);
            assert_eq!(sha256(&path).unwrap(), digest);
            path
        };
        let read = |path: &Path| -> Value { serde_json::from_slice(&read(path).unwrap()).unwrap() };
        let index = read(&layout.join("index.json"));
        let name = &index["manifests"][0]["annotations"]["io.containerd.image.name"];
        assert_eq!(name, "ghcr.io/eribertocz/nucifraga:0.1.0");
        let manifest = read(&blob(&index["manifests"][0]["digest"]));
        let layer = blob(&manifest["layers"][0]["digest"]);
        let mut list = Command::new("tar");
        list.args(["--list", "--verbose", "--gzip", "--file"])
            .arg(&layer);
        let lines = process::read(&mut list).unwrap();
        let configuration = read(&blob(&manifest["config"]["digest"]));
        let lines = lines.lines().map(str::to_owned).collect();
        (lines, configuration, layer)
    }
}

impl Drop for Packed {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

/// This version, with another commit.
fn version() -> Release {
    Release {
        version: "0.1.0".to_owned(),
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        repository: "https://github.com/eribertocz/nucifraga".to_owned(),
    }
}

/// The files of C6 for a version, without the signatures.
fn expected() -> BTreeSet<String> {
    let mut names = BTreeSet::from(
        ["release.json", "sha256sums.txt", "second-build.txt"]
            .map(|ending| format!("nucifraga-0.1.0-{ending}")),
    );
    for (platform, endings) in [
        ("linux-arm64", &["tar.gz", "cdx.json", "oci.tar"][..]),
        ("linux-x86-64", &["tar.gz", "cdx.json", "oci.tar"]),
        ("macos-arm64", &["tar.gz", "cdx.json"]),
        ("macos-x86-64", &["tar.gz", "cdx.json"]),
        ("windows-x86-64", &["zip", "cdx.json"]),
    ] {
        names.extend(
            endings
                .iter()
                .map(|one| format!("nucifraga-0.1.0-{platform}.{one}")),
        );
    }
    names
}

#[test]
fn del_1_1_every_platform_has_its_files_and_the_sheet_names_them() {
    let packed = Packed::new("files");
    let written = BTreeSet::from_iter(names(&packed.release).unwrap());
    assert_eq!(written, expected());
    let sheet = packed.sheet();
    let files = sheet["files"].as_array().unwrap();
    // The sheet, the checksums and what is not of C6 are not in it.
    assert_eq!(files.len(), expected().len() - 3);
    for file in files {
        let path = packed.release.join(file["name"].as_str().unwrap());
        assert_eq!(file["sha256"], sha256(&path).unwrap());
        assert_eq!(file["size"], fs::metadata(&path).unwrap().len());
    }
    let mut check = Command::new("sha256sum");
    check.current_dir(&packed.release);
    let sums = "nucifraga-0.1.0-sha256sums.txt";
    let checked = process::read(check.args(["--check", "--strict", sums])).unwrap();
    assert_eq!(checked.lines().count(), expected().len() - 1);
}

#[test]
fn del_1_4_each_archive_has_at_its_root_the_program_and_its_papers() {
    let packed = Packed::new("archives");
    for platform in &PLATFORMS {
        let file = packed.release.join(file_names::archive(platform, "0.1.0"));
        let folder = packed.unpack(&file, "unpacked");
        let program = platform.program();
        let mut expected = vec!["LICENSE", "NOTICES", program.as_str()];
        match platform.system {
            System::Linux => expected.push("nucifraga.service"),
            System::Macos => expected.push("nucifraga.plist"),
            System::Windows => {}
        }
        expected.sort_unstable();
        assert_eq!(names(&folder).unwrap(), expected, "{}", platform.name);
        assert_eq!(read(&folder.join(&program)).unwrap(), PROGRAM.as_bytes());
        // Each library is there with the text of its licence.
        let notices = fs::read_to_string(folder.join("NOTICES")).unwrap();
        for library in ["tokio 1.54.2", "aws-lc-sys "] {
            assert!(notices.matches(library).count() > 1, "{library}");
        }
        assert!(notices.contains("The above copyright notice and this permission notice"));
        assert!(notices.contains("\nThe standard library of Rust:\n\n"));
        assert!(notices.contains("University of Illinois at Urbana-Champaign"));
        assert!(!notices.contains("</"));
        let has_musl = notices.contains("\nmusl:\n");
        assert_eq!(has_musl, matches!(platform.system, System::Linux));
    }
}

#[test]
fn del_1_4_the_program_can_be_run_and_nothing_else_can() {
    use std::os::unix::fs::PermissionsExt;

    let packed = Packed::new("modes");
    let file = packed.release.join("nucifraga-0.1.0-linux-x86-64.tar.gz");
    let folder = packed.unpack(&file, "unpacked");
    for name in names(&folder).unwrap() {
        let mode = fs::metadata(folder.join(&name))
            .unwrap()
            .permissions()
            .mode();
        let expected = if name == "nucifraga" { 0o755 } else { 0o644 };
        assert_eq!(mode & 0o777, expected, "{name}");
    }
}

#[test]
fn del_1_4_each_component_has_its_licence() {
    let packed = Packed::new("components");
    let allowed = fs::read_to_string(this_repository().root().join("deny.toml")).unwrap();
    for platform in &PLATFORMS {
        let list = packed.json(&file_names::components(platform, "0.1.0"));
        let components = list["components"].as_array().unwrap();
        let named = |name: &str| components.iter().any(|one| one["name"] == name);
        assert!(["nucifraga", "std", "tokio"].iter().all(|one| named(one)));
        assert_eq!(named("musl"), matches!(platform.system, System::Linux));
        // Only for tests, and only of Windows.
        assert!(!named("proptest"));
        assert_eq!(named("windows-sys"), platform.system == System::Windows);
        for component in components {
            let license = component["licenses"][0]["expression"].as_str().unwrap();
            let known = allowed.lines().any(|line| {
                let line = line.trim().trim_matches(['"', ',']);
                !line.is_empty() && license.contains(line)
            });
            assert!(known, "{component}");
        }
    }
}

#[test]
fn del_1_4_the_components_name_the_c_library_that_the_compiler_has() {
    let mut rustc = Command::new("rustc");
    let folder = process::read(rustc.args(["--print", "sysroot"])).unwrap();
    let inside = "lib/rustlib/x86_64-unknown-linux-musl/lib/self-contained/libc.a";
    let library = Path::new(folder.trim()).join(inside);
    // Only the job that builds the version has it.
    if let Ok(content) = fs::read(library) {
        let version = format!("\0{}\0", components::MUSL);
        assert!(
            content
                .windows(version.len())
                .any(|one| one == version.as_bytes())
        );
    }
}

#[test]
fn del_1_3_the_image_has_one_program_no_shell_and_its_user_is_not_0() {
    let packed = Packed::new("image");
    for architecture in ["arm64", "x86-64"] {
        let (files, configuration, layer) = packed.image(architecture);
        let run: Vec<&String> = files
            .iter()
            .filter(|line| line.starts_with('-') && line.contains('x'))
            .filter(|line| line.split(' ').next().unwrap().contains('x'))
            .collect();
        assert_eq!(run.len(), 1, "{files:#?}");
        assert!(run[0].ends_with(" usr/local/bin/nucifraga"));
        assert_eq!(configuration["config"]["User"], "65532:65532");
        assert_eq!(
            configuration["config"]["Entrypoint"][0],
            "/usr/local/bin/nucifraga"
        );
        // Its storage is of that user, and nobody else enters.
        let storage = files.last().unwrap();
        assert!(storage.starts_with("drwx------ 65532/65532 "), "{storage}");
        assert!(storage.ends_with(" var/lib/nucifraga/"));
        let folder = packed.unpack(&layer, "layer");
        let program = read(&folder.join("usr/local/bin/nucifraga")).unwrap();
        assert_eq!(program, PROGRAM.as_bytes());
    }
}

#[test]
fn del_1_3_the_image_has_nothing_but_the_program_and_its_papers() {
    let (files, ..) = Packed::new("alone").image("x86-64");
    let files: Vec<&str> = files
        .iter()
        .filter(|line| !line.starts_with('d'))
        .map(|line| line.rsplit(' ').next().unwrap())
        .collect();
    let papers = ["LICENSE", "NOTICES"].map(|name| format!("usr/share/doc/nucifraga/{name}"));
    assert_eq!(files[0], "usr/local/bin/nucifraga");
    assert_eq!(files[1..], papers);
}

#[test]
fn del_4_6_the_images_that_are_sent_are_those_of_the_sheet() {
    let packed = Packed::new("list");
    let to = packed.root.join("images");
    image_list::join(&version(), &packed.release, &to).unwrap();
    let json = |path: &Path| -> Value { serde_json::from_slice(&read(path).unwrap()).unwrap() };
    let digest = |value: &Value| value["digest"].as_str().unwrap().to_owned();
    let index = json(&to.join("index.json"));
    let list = digest(&index["manifests"][0]).replace("sha256:", "blobs/sha256/");
    let list = json(&to.join(list));
    let sent: Vec<(String, Value)> = list["manifests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (digest(one), one["platform"]["architecture"].clone()))
        .collect();
    let sheet = packed.sheet();
    let files = sheet["files"].as_array().unwrap().iter();
    let said: Vec<&str> = files
        .filter_map(|file| file["image_digest"].as_str())
        .collect();
    assert_eq!(said.len(), 2);
    let expected = [
        (said[0].to_owned(), "arm64".into()),
        (said[1].to_owned(), "amd64".into()),
    ];
    assert_eq!(sent, expected);
    // A sheet of other images is noticed.
    let path = packed.release.join(sheet::name("0.1.0"));
    let other = fs::read_to_string(&path).unwrap().replace(said[1], said[0]);
    fs::write(&path, other).unwrap();
    assert!(image_list::join(&version(), &packed.release, &to).is_err());
}

/// The guide shows each digest with `grep -A 1`, and the line after it says of which processor it is.
#[test]
fn del_1_3_the_sheet_says_after_each_digest_of_which_image_it_is() {
    let packed = Packed::new("digests");
    let sheet = packed.release.join("nucifraga-0.1.0-release.json");
    let sheet = fs::read_to_string(sheet).unwrap();
    let lines: Vec<&str> = sheet.lines().collect();
    let after: Vec<&str> = lines
        .windows(2)
        .filter(|pair| pair[0].contains("\"image_digest\": \"sha256:"))
        .map(|pair| pair[1].trim())
        .collect();
    let named = ["arm64", "x86-64"]
        .map(|processor| format!("\"name\": \"nucifraga-0.1.0-linux-{processor}.oci.tar\","));
    assert_eq!(after, named);
}

#[test]
fn thr_4_6_packing_twice_gives_the_same_bytes() {
    let packed = Packed::new("twice");
    let again = packed.root.join("again");
    packed.pack(&again);
    for name in names(&packed.release).unwrap() {
        let (first, second) = (read(&packed.release.join(&name)), read(&again.join(&name)));
        assert!(first.unwrap() == second.unwrap(), "{name}");
    }
}

#[test]
fn thr_4_6_what_each_second_build_gave_is_published() {
    let packed = Packed::new("different");
    let published = packed.release.join("nucifraga-0.1.0-second-build.txt");
    let published = fs::read_to_string(published).unwrap();
    let names = PLATFORMS.map(|platform| format!("{}\n", platform.name));
    assert_eq!(published, names.concat());
}

#[test]
fn del_4_6_the_sheet_states_what_is_easy_to_forget() {
    let sheet = Packed::new("sheet").sheet();
    assert_eq!(sheet["version"], "0.1.0");
    assert_eq!(sheet["source"]["tag"], "v0.1.0");
    assert_eq!(sheet["source"]["commit"], version().commit);
    let repository = this_repository();
    let workflow = sheet["source"]["release_workflow"].as_str().unwrap();
    assert!(repository.exists(workflow), "{workflow}");
    assert_eq!(sheet["stop_seconds"], 30);
    assert_eq!(sheet["identity"]["several_issuers"], true);
    assert_eq!(
        sheet["upgrade"]["configuration_changes"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(sheet["upgrade"]["downgrade"], "restore_only");
    assert!(sheet["resources"]["memory_mib"].as_u64().unwrap() > 0);
    let images = sheet["files"].as_array().unwrap().iter();
    let images: Vec<&str> = images
        .filter(|file| file["role"] == "image")
        .map(|file| file["platform"].as_str().unwrap())
        .collect();
    assert_eq!(images, ["linux-arm64", "linux-x86-64"]);
    // Each contract that it gives is one of the repository.
    for contract in sheet["provides"].as_array().unwrap() {
        let name = contract["name"].as_str().unwrap();
        let major = contract["version"]
            .as_str()
            .unwrap()
            .split('.')
            .next()
            .unwrap();
        assert!(repository.exists(&format!("contracts/schemas/{name}-{major}.schema.json")));
    }
    // It names no key that the configuration does not have.
    let keys = sheet["configuration"]["reference"].as_str().unwrap();
    let page = keys.split_once("/blob/v0.1.0/").unwrap().1;
    assert!(Repository::new(repository.root()).exists(page), "{page}");
}

#[test]
fn del_1_1_each_platform_has_the_names_of_c6() {
    let names = |platform: &Platform| {
        let mut names = vec![
            file_names::archive(platform, "1.2.3"),
            file_names::components(platform, "1.2.3"),
        ];
        if let System::Linux = platform.system {
            names.push(file_names::image(platform, "1.2.3"));
        }
        names
    };
    let expected = [
        "nucifraga-1.2.3-linux-arm64.tar.gz",
        "nucifraga-1.2.3-linux-arm64.cdx.json",
        "nucifraga-1.2.3-linux-arm64.oci.tar",
        "nucifraga-1.2.3-linux-x86-64.tar.gz",
        "nucifraga-1.2.3-linux-x86-64.cdx.json",
        "nucifraga-1.2.3-linux-x86-64.oci.tar",
        "nucifraga-1.2.3-macos-arm64.tar.gz",
        "nucifraga-1.2.3-macos-arm64.cdx.json",
        "nucifraga-1.2.3-macos-x86-64.tar.gz",
        "nucifraga-1.2.3-macos-x86-64.cdx.json",
        "nucifraga-1.2.3-windows-x86-64.zip",
        "nucifraga-1.2.3-windows-x86-64.cdx.json",
    ];
    let written: Vec<String> = PLATFORMS.iter().flat_map(names).collect();
    assert_eq!(written, expected);
}
