use std::fs;

use crate::release::comparison::compare;
use crate::release::platforms::{PLATFORMS, Platform, System};
use crate::tests::invented::Invented;

#[test]
fn thr_4_6_a_second_build_that_is_different_is_said() {
    let invented = Invented::new(&[
        ("first/nucifraga", "invented program"),
        ("second/nucifraga", "invented program"),
    ]);
    let root = invented.repository.root();
    let linux = &PLATFORMS[1];
    let compared = || compare(linux, &root.join("first"), &root.join("second")).unwrap();
    assert_eq!(
        compared(),
        "linux-x86-64: the second build gives the same 16 bytes\n"
    );
    fs::write(root.join("second/nucifraga"), "invented prOgrAm.").unwrap();
    assert_eq!(
        compared(),
        "linux-x86-64: the second build is different: 16 bytes and 17, and 2 of those they share\n"
    );
    fs::remove_file(root.join("second/nucifraga")).unwrap();
    assert!(compare(linux, &root.join("first"), &root.join("second")).is_err());
}

#[test]
fn del_1_1_each_platform_has_the_names_of_c6() {
    let names = |platform: &Platform| {
        let mut names = vec![platform.archive("1.2.3"), platform.components("1.2.3")];
        if let System::Linux(_) = platform.system {
            names.push(platform.image("1.2.3"));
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
    // Whoever builds is one of them.
    assert!(PLATFORMS.contains(Platform::here().unwrap()));
}
