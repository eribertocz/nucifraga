//! How it begins, and why it does not (DEL-4.3, OPS-1.1, STO-1.9).

use std::path::Path;

use super::process::{Folder, output, wait_until};

#[test]
fn del_4_3_http_of_the_computer_itself_starts_and_says_that_it_is_new_only_once() {
    let folder = Folder::new();
    let ready = "Nucifraga 0.1.0 is ready at http://localhost:1.";
    for expected in [&["This is a new installation.", ready][..], &[ready]] {
        let (service, lines) = folder.start_and_hear();
        let messages: Vec<&str> = lines.iter().map(|line| line.message()).collect();
        assert_eq!(messages, expected);
        assert_eq!(service.ask("GET /readyz HTTP/1.1").state, "200");
        let probe = folder.probe();
        assert_eq!(probe.status.code(), Some(0));
        assert_eq!(probe.stdout, b"It answers.\n");
        service.stop_in_order();
    }
}

/// Its answers from the first one: it is alive, then ready, and never the contrary.
#[test]
fn ops_1_2_until_its_storage_is_open_it_is_alive_and_not_ready() {
    let folder = Folder::new();
    loop {
        let mut service = folder.begin();
        let mut states: Vec<String> = Vec::new();
        wait_until("it is ready, or it ends", || {
            if service.process.try_wait().unwrap().is_some() {
                return true;
            }
            if service.connect().is_ok() {
                assert_eq!(service.ask("GET /healthz HTTP/1.1").state, "200");
                let state = service.ask("GET /readyz HTTP/1.1").state;
                assert!(state == "503" || state == "200", "{state}");
                states.push(state);
            }
            states.last().is_some_and(|state| state == "200")
        });
        // Whoever took its port meanwhile may be the one that answered.
        let lines = service.until_ready();
        let last = lines.last().unwrap();
        if last.code() != Some("NUC_DEL_LISTEN") {
            assert!(last.message().contains("is ready"), "{lines:?}");
            return;
        }
        folder.move_elsewhere();
    }
}

#[test]
fn txt_1_1_an_error_is_told_in_the_language_of_whoever_asks() {
    let folder = Folder::new();
    let service = folder.start();
    let ask = |more: &str| service.ask(&format!("GET /a HTTP/1.1{more}"));
    let answer = ask("\r\nAccept-Language: es");
    assert_eq!(answer.state, "404");
    let error = answer.error();
    assert_eq!(error.message.as_str(), "Esa dirección no existe.");
    let id = answer.head("x-request-id").unwrap();
    assert_eq!(id, error.request_id.as_str());
    let message = ask("").error().message;
    assert_eq!(message.as_str(), "That address does not exist.");
    let large = service.ask("POST /healthz HTTP/1.1\r\nContent-Length: 1048577");
    assert_eq!(large.state, "413");
    let message = large.error().message;
    assert!(message.as_str().ends_with(": 1.0 MiB."));
}

#[test]
fn sto_1_9_a_second_one_says_that_the_storage_is_in_use_and_not_that_the_port_is() {
    let folder = Folder::new();
    let service = folder.start();
    let (exit, lines) = service.folder.refused();
    assert_eq!(exit, 4);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].code(), Some("NUC_STO_LOCKED"));
    // The first one does not notice.
    assert_eq!(service.ask("GET /readyz HTTP/1.1").state, "200");
    service.stop_in_order();
}

#[test]
fn ops_1_1_a_port_that_is_busy_is_told_and_nothing_begins() {
    let folder = Folder::new();
    let busy = folder.take_port();
    let (exit, lines) = folder.refused();
    drop(busy);
    assert_eq!(exit, 1);
    let last = lines.last().unwrap();
    assert_eq!(last.code(), Some("NUC_DEL_LISTEN"));
    let place = format!("127.0.0.1, port {}.", folder.port());
    assert!(last.message().contains(&place), "{last:?}");
    assert_eq!(names(&folder.data()), ["lock"]);
}

fn names(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).unwrap();
    let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<String> = names.collect();
    names.sort();
    names
}

#[test]
fn ops_1_1_what_its_storage_refuses_is_its_last_line_and_its_code() {
    let folder = Folder::new();
    folder.start().stop_in_order();
    let refused = |exit: i32, code: &str| {
        let (ended, lines) = folder.refused();
        let last = lines.last().unwrap();
        assert_eq!((ended, last.code()), (exit, Some(code)), "{lines:?}");
    };
    folder.configure("b.key");
    refused(3, "NUC_STO_KEY");
    folder.configure("a.key");
    let format = folder.data().join("format");
    std::fs::write(&format, "nucifraga 2\n").unwrap();
    refused(4, "NUC_DEL_STATE_NEWER");
    std::fs::write(&format, "nucifraga 0\n").unwrap();
    refused(5, "NUC_STO_DAMAGED");
    std::fs::remove_file(&format).unwrap();
    std::fs::write(folder.data().join("of somebody"), "").unwrap();
    refused(5, "NUC_STO_DAMAGED");
    std::fs::remove_dir_all(folder.data()).unwrap();
    std::fs::write(folder.data(), "").unwrap();
    refused(4, "NUC_STO_UNAVAILABLE");
    std::fs::remove_file(folder.data()).unwrap();
}

#[test]
fn del_4_3_on_another_address_without_encryption_it_refuses_to_start() {
    let folder = Folder::with("http://localhost:1", "listen_address = \"0.0.0.0\"");
    let (exit, lines) = folder.refused();
    assert_eq!(exit, 3);
    let codes: Vec<_> = lines.iter().map(|line| line.code().unwrap()).collect();
    assert_eq!(codes, ["NUC_DEL_CONFIGURATION"; 2]);
    assert!(!folder.data().exists());
}

#[test]
fn ops_1_3_what_was_badly_written_goes_to_the_log_too() {
    let folder = Folder::new();
    for more in ["--jason", "a", "--json --json"] {
        let mut program = folder.command("serve");
        let ended = {
            program.args(more.split(' '));
            output(program)
        };
        assert_eq!(ended.status.code(), Some(2));
        let said = String::from_utf8(ended.stdout).unwrap();
        assert!(said.starts_with("{\"code\":\"NUC_DEL_COMMAND\""), "{said}");
        assert_eq!(said.lines().count(), 1);
    }
    std::fs::remove_file(folder.path.join("nucifraga.toml")).unwrap();
    let (exit, lines) = folder.refused();
    assert_eq!(exit, 3);
    assert_eq!(lines[0].code(), Some("NUC_DEL_CONFIGURATION"));
}

/// Something strange in the reserve, which closes nothing else.
#[test]
fn sto_4_13_what_stays_closed_is_told_before_it_is_ready() {
    let folder = Folder::new();
    folder.start().stop_in_order();
    let strange = folder.data().join("reserve").join("strange");
    std::fs::create_dir(strange).unwrap();
    let (service, lines) = folder.start_and_hear();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[0].code(), Some("NUC_STO_DAMAGED"));
    assert!(lines[0].message().contains(": reserve/strange."));
    service.stop_in_order();
}

/// Something strange in a stream, which nobody looks at until it is ready.
#[test]
fn sto_4_13_what_was_left_half_done_in_a_stream_is_told_in_the_log_and_goes() {
    let folder = Folder::new();
    folder.start().stop_in_order();
    let mission = folder.data().join("streams").join("mission");
    std::fs::create_dir_all(mission.join("m1").join(".tmp-00")).unwrap();
    std::fs::create_dir(mission.join("m2")).unwrap();
    std::fs::write(mission.join("m2").join(".tmp-00"), "half").unwrap();
    let (mut service, mut lines) = folder.start_and_hear();
    wait_until("what was half done is ended", || {
        !mission.join("m2").exists()
    });
    assert!(mission.join("m1").exists());
    service.stop();
    let (exit, last) = service.end();
    assert_eq!(exit, Some(0));
    lines.extend(last);
    let told = lines
        .iter()
        .filter(|line| line.message().contains("streams/mission/m1"));
    let codes: Vec<_> = told.map(|line| line.code()).collect();
    assert_eq!(codes, [Some("NUC_STO_DAMAGED")]);
}

/// Neither the storage nor its key are looked at, nor any other key: the disk where they are may not answer.
#[test]
fn ops_1_2_probe_needs_only_where_the_service_listens() {
    let folder = Folder::new();
    let service = folder.start();
    let configuration = format!(
        "[server]\naddress = \"http://localhost:1\"\nlisten_port = {}\n[storage]\npath = 1\n",
        folder.port()
    );
    std::fs::write(folder.path.join("nucifraga.toml"), configuration).unwrap();
    assert_eq!(folder.probe().status.code(), Some(0));
    service.stop_in_order();
}
