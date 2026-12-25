//! Where a configuration says that the service listens (DEL-4.3, OPS-1.2).

use super::folder::{Folder, REQUIRED, complete, faults, with};
use crate::configuration::{Listening, examine};

fn listening(folder: &Folder, configuration: &str) -> Option<Listening> {
    examine(&folder.configured(configuration)).listening().ok()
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
