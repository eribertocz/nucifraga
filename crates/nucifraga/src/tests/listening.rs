//! Where a configuration says that the service listens (DEL-4.3, OPS-1.2).

use std::path::PathBuf;

use super::folder::{Folder, REQUIRED, complete, faults, with};
use crate::answer::Answer;
use crate::configuration::{Listening, examine_on, find_service};
use crate::texts::{Catalog, Language};

fn listening(folder: &Folder, configuration: &str) -> Option<Listening> {
    find_service(&folder.configured(configuration)).0.ok()
}

#[test]
fn cfg_1_3_without_saying_it_it_listens_only_on_this_computer() {
    let folder = Folder::new();
    let one = listening(&folder, REQUIRED).unwrap();
    assert_eq!(one.place.to_string(), "127.0.0.1:47403");
    assert_eq!(one.near(), one.place);
    assert_eq!(one.address, "https://nucifraga.example.com");
    assert_eq!(one.name(), "nucifraga.example.com");
    assert!(one.files.is_none());
    assert!(listening(&folder, &complete()).unwrap().files.is_some());
}

#[test]
fn ops_1_2_what_listens_everywhere_is_asked_on_the_computer_itself() {
    let folder = Folder::new();
    for (listens, place, near) in [
        ("0.0.0.0", "0.0.0.0:81", "127.0.0.1:81"),
        ("::", "[::]:81", "[::1]:81"),
        ("192.0.2.7", "192.0.2.7:81", "192.0.2.7:81"),
        ("::1", "[::1]:81", "[::1]:81"),
    ] {
        let lines = format!("listen_address = \"{listens}\"\nlisten_port = 81");
        let one = listening(&folder, &with("server", &lines)).unwrap();
        assert_eq!(one.place.to_string(), place);
        assert_eq!(one.near().to_string(), near);
    }
}

/// A service that runs is healthy although somebody has just written badly another key.
#[test]
fn ops_1_2_only_the_keys_of_the_door_are_needed_to_find_it() {
    let folder = Folder::new();
    let wrong = with("notices", "per_day = 1000");
    assert_eq!(faults(&folder, &wrong).len(), 1);
    assert!(listening(&folder, &wrong).is_some());
    for wrong in [
        with("server", "listen_port = 0"),
        with("server", "listen_port = \"81\""),
        with("server", "listen_address = \"localhost\""),
        with("server", "listen_address = 1"),
        REQUIRED.replace(
            "https://nucifraga.example.com",
            "http://nucifraga.example.com",
        ),
        REQUIRED.replace("address = \"https://nucifraga.example.com\"", ""),
        "=".to_owned(),
    ] {
        assert!(listening(&folder, &wrong).is_none(), "{wrong}");
        assert!(!faults(&folder, &wrong).is_empty());
    }
}

#[test]
fn del_4_3_http_is_only_of_the_computer_itself() {
    let folder = Folder::new();
    let local = REQUIRED.replace("https://nucifraga.example.com", "http://localhost:47403");
    assert_eq!(faults(&folder, &local), [""; 0]);
    for (listens, count) in [("127.0.0.2", 0), ("::1", 0), ("0.0.0.0", 2), ("::", 2)] {
        let line = format!("[server]\nlisten_address = \"{listens}\"");
        let said = faults(&folder, &local.replacen("[server]", &line, 1));
        assert_eq!(said.len(), count, "{listens}: {said:?}");
    }
    for other in ["http://localhost", "http://127.0.0.1:47403", "http://a.b:1"] {
        let file = REQUIRED.replace("https://nucifraga.example.com", other);
        assert_eq!(faults(&folder, &file).len(), 1, "{other}");
    }
}

/// The kind of the disk is what the test says: nobody mounts one here.
#[test]
fn sto_1_4_check_and_serve_refuse_a_storage_on_a_disk_of_the_network() {
    let folder = Folder::new();
    let file = folder.configured(REQUIRED);
    let data = folder.path("data");
    let on = |place: PathBuf| examine_on(&file, move |path| path == place);
    assert_eq!(on(folder.path("other")).faults.count(), 0);
    let examined = on(data);
    // `check` tells what there is in `faults`, and `serve` begins with the storage.
    for faults in [examined.faults.clone(), examined.storage().err().unwrap()] {
        let answer = Answer::new("check", faults, Vec::new());
        assert_eq!(answer.exit(), 3);
        let said = answer.sentences(&Catalog::of(Language::English).unwrap());
        let begins =
            "NUC_DEL_CONFIGURATION The folder of storage.path is on a disk of the network.";
        assert!(said.unwrap().starts_with(begins));
    }
}

/// Each fault of the keys of the door, and none of the others.
#[test]
fn ops_1_2_what_is_wrong_where_it_listens_is_told() {
    let folder = Folder::new();
    let file = folder.configured("notices = 1\n[server]\nlisten_port = 0\n");
    let (listening, _) = find_service(&file);
    assert_eq!(listening.err().unwrap().count(), 2);
}
