use crate::tests::invented::this_repository;

/// The connections of THR-4.5 and what the storage and the rest need besides.
const ENOUGH: u32 = 500 + 64;

/// The numbers that come after these words, wherever they are.
fn numbers(text: &str, after: &str) -> Vec<u32> {
    let parts = text.split(after).skip(1);
    let digits = parts.map(|part| {
        let part = part.trim_start_matches(|one: char| !one.is_ascii_digit());
        part.split(|one: char| !one.is_ascii_digit())
            .next()
            .unwrap()
    });
    digits.map(|digits| digits.parse().unwrap()).collect()
}

#[test]
fn thr_4_5_what_starts_the_service_lets_it_open_the_files_that_it_needs() {
    let repository = this_repository();
    let linux = repository.read("packaging/nucifraga.service").unwrap();
    let macos = repository.read("packaging/nucifraga.plist").unwrap();
    let asked = [
        numbers(&linux, "\nLimitNOFILE="),
        numbers(&macos, "<key>NumberOfFiles</key>"),
    ];
    // On macOS, the one that is used and the greatest one.
    assert_eq!([asked[0].len(), asked[1].len()], [1, 2]);
    assert!(
        asked.iter().flatten().all(|files| *files >= ENOUGH),
        "{asked:?}"
    );
}

#[test]
fn del_4_6_what_starts_the_service_waits_for_its_end() {
    let repository = this_repository();
    let sheet = crate::release::sheet::fixed(&repository).unwrap();
    let promised = sheet["stop_seconds"].as_u64().unwrap();
    for (page, key) in [
        ("packaging/nucifraga.service", "\nTimeoutStopSec="),
        ("packaging/nucifraga.plist", "<key>ExitTimeOut</key>"),
    ] {
        let waits = numbers(&repository.read(page).unwrap(), key);
        assert!(waits.len() == 1 && u64::from(waits[0]) > promised, "{page}");
    }
}

#[test]
fn del_4_4_it_needs_nothing_of_the_other_modules() {
    let sheet = crate::release::sheet::fixed(&this_repository()).unwrap();
    assert_eq!(sheet["accepts"].as_array().unwrap().len(), 0);
    let bindings = &sheet["configuration"]["bindings"];
    assert_eq!(bindings["peers"].as_object().unwrap().len(), 0);
}
