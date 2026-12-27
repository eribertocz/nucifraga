//! The service and the commands that copy and restore what it keeps (STO-4.1, STO-4.10, STO-4.14, OPS-3.3).

use super::process::{Folder, Line, output};

/// Its code of exit and what it says.
fn run(folder: &Folder, words: &[&str]) -> (i32, String) {
    let mut program = folder.command(words[0]);
    program.args(&words[1..]);
    let ended = output(program);
    assert!(ended.stderr.is_empty(), "{ended:?}");
    (
        ended.status.code().unwrap(),
        String::from_utf8(ended.stdout).unwrap(),
    )
}

fn told_kept(lines: &[Line]) -> Vec<&str> {
    let messages = lines.iter().map(Line::message);
    messages
        .filter(|message| {
            message.starts_with("What there was before is kept in replaced and takes ")
        })
        .collect()
}

#[test]
fn sto_4_10_a_service_is_copied_while_it_runs_and_says_what_a_restore_left() {
    let folder = Folder::new();
    let service = folder.start();
    assert_eq!(run(&folder, &["backup", "copy"]).0, 0);
    let (exit, said) = run(&folder, &["restore", "copy"]);
    assert_eq!(exit, 4);
    assert!(
        said.starts_with("NUC_STO_LOCKED Another Nucifraga is using the same data."),
        "{said}"
    );
    // Apart, it does not notice it.
    assert_eq!(run(&folder, &["restore", "copy", "--to", "apart"]).0, 0);
    assert_eq!(service.ask("GET /readyz HTTP/1.1").state, "200");
    service.stop_in_order();

    let (exit, said) = run(&folder, &["restore", "copy"]);
    assert_eq!(exit, 0, "{said}");
    // It is said at each start, and not even many of them delete it.
    for _ in 0..3 {
        let mut service = folder.start();
        // It is looked for once it is ready.
        let line = service.line().unwrap();
        assert_eq!(told_kept(std::slice::from_ref(&line)).len(), 1, "{line:?}");
        let ways = "run: nucifraga restore --undo --config nucifraga.toml.";
        assert!(line.message().contains(ways), "{line:?}");
        service.stop_in_order();
        assert!(folder.data().join("replaced/format").exists());
    }
    assert_eq!(run(&folder, &["restore", "--keep"]).0, 0);
    let mut service = folder.start();
    service.stop();
    let (exit, lines) = service.end();
    assert_eq!(exit, Some(0));
    assert_eq!(told_kept(&lines), [""; 0]);
}

/// The storage is good: the service starts, and what it says does not advise leaving it.
#[test]
fn sto_4_11_the_start_says_what_is_in_the_way_of_a_restore_and_goes_on() {
    let folder = Folder::new();
    folder.start().stop_in_order();
    std::fs::write(folder.data().join("replaced"), "of somebody").unwrap();
    let is_said = |line: &Line| {
        let start = "Something is in a place that a restore needs: replaced.";
        let end = "That alone needs no restore, and until then restore does not work here.";
        line.message().starts_with(start) && line.message().ends_with(end)
    };
    let (mut service, lines) = folder.start_and_hear();
    assert!(lines.iter().any(is_said), "{lines:?}");
    // And whoever says each day what is kept, once it is ready.
    let line = service.line().unwrap();
    assert!(is_said(&line), "{line:?}");
    service.stop_in_order();
}

/// A restore that a killed process left half done is ended before anything else.
#[test]
fn sto_4_11_the_start_ends_a_restore_that_was_cut() {
    let folder = Folder::new();
    folder.start().stop_in_order();
    assert_eq!(run(&folder, &["backup", "copy"]).0, 0);
    let data = folder.data();
    // As it is left when all that comes in is there and one entry was already moved.
    for made in ["restoring", "replaced"] {
        std::fs::create_dir(data.join(made)).unwrap();
    }
    std::fs::rename(data.join("format"), data.join("replaced/format")).unwrap();
    let copy = folder.path.join("copy");
    for file in ["format", "installation", "backup.json", "backup.sha256"] {
        std::fs::copy(copy.join(file), data.join("restoring").join(file)).unwrap();
    }
    std::fs::create_dir_all(data.join("restoring/keys/_")).unwrap();
    for key in std::fs::read_dir(copy.join("keys/_")).unwrap() {
        let key = key.unwrap();
        std::fs::copy(
            key.path(),
            data.join("restoring/keys/_").join(key.file_name()),
        )
        .unwrap();
    }
    let hash = std::fs::read_to_string(copy.join("backup.sha256")).unwrap();
    std::fs::write(
        data.join("restoring/complete"),
        format!("first\n{hash}format\ninstallation\nkeys\n"),
    )
    .unwrap();
    let (exit, said) = run(&folder, &["backup", "other"]);
    assert_eq!(exit, 4);
    assert!(
        said.starts_with("NUC_STO_LOCKED A restore was left half done."),
        "{said}"
    );
    // The browser of files of the system leaves something there, and with it out of there the restore is ended.
    let stray = data.join("restoring/.DS_Store");
    std::fs::write(&stray, "mine").unwrap();
    let told = "A restore was left half done, and there is something that it does not expect: restoring/.DS_Store. \
        It was not used or touched. Move it out of the data folder, without deleting it, and try again.";
    let (exit, lines) = folder.refused();
    assert_eq!((exit, lines.len()), (5, 1));
    assert!(lines[0].message().starts_with(told), "{lines:?}");
    let (exit, said) = run(&folder, &["restore", "copy"]);
    assert_eq!(exit, 5);
    assert!(said.contains(told), "{said}");
    std::fs::rename(&stray, folder.path.join("moved")).unwrap();
    folder.start().stop_in_order();
    assert!(!data.join("restoring").exists() && data.join("replaced/keys/_/names").exists());
    assert!(data.join("format").exists());
}

#[test]
fn sto_4_14_a_service_whose_places_are_one_inside_another_does_not_start() {
    let folder = Folder::new();
    let file = folder.path.join("nucifraga.toml");
    let written = std::fs::read_to_string(&file).unwrap();
    let outside = format!(
        "[audit]\noutside_copy = {{ path = '{}' }}",
        folder.data().join("outside").display()
    );
    std::fs::write(&file, written.replace("[audit]", &outside)).unwrap();
    let (exit, lines) = folder.refused();
    assert_eq!((exit, lines.len()), (3, 1));
    let said = "audit.outside_copy.path and storage.path do not agree.";
    assert!(lines[0].message().starts_with(said), "{lines:?}");
    assert!(!folder.data().exists());
}
