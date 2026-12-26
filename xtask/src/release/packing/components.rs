//! The list of components of each archive, in CycloneDX (DEL-1.4).

use serde_json::{Map, Value, json};

use crate::dependencies::Delivered;
use crate::release::Release;
use crate::release::platforms::{PROGRAM, Platform, System};

/// The C library that the compiler puts inside the programs of Linux. A test looks at whether it is still this one.
pub(super) const MUSL: &str = "1.2.5";

/// `compiler` is its version, which is that of the standard library.
pub(super) fn components(
    release: &Release,
    platform: &Platform,
    compiler: &str,
    libraries: &[Delivered],
) -> Value {
    let mut list = vec![
        component("application", PROGRAM, &release.version, "Apache-2.0"),
        component("library", "std", compiler, "Apache-2.0 OR MIT"),
    ];
    if let System::Linux = platform.system {
        list.push(component("library", "musl", MUSL, "MIT"));
    }
    list.extend(libraries.iter().map(|one| {
        let mut library = component("library", &one.name, &one.version, &one.license);
        // The only sign of a version that an address does not admit as it is.
        let version = one.version.replace('+', "%2B");
        let address = format!("pkg:cargo/{}@{version}", one.name);
        library.insert("purl".to_owned(), address.into());
        library
    }));
    json!({
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {
            "component": { "type": "application", "name": PROGRAM, "version": release.version },
        },
        "components": list,
    })
}

fn component(kind: &str, name: &str, version: &str, license: &str) -> Map<String, Value> {
    Map::from_iter([
        ("type".to_owned(), kind.into()),
        ("name".to_owned(), name.into()),
        ("version".to_owned(), version.into()),
        ("licenses".to_owned(), json!([{ "expression": license }])),
    ])
}
