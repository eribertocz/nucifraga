use std::fs;

use crate::release::comparison::compare;
use crate::release::platforms::{PLATFORMS, Platform};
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
fn thr_4_6_whoever_builds_is_one_of_the_platforms() {
    assert!(PLATFORMS.contains(Platform::here().unwrap()));
}
