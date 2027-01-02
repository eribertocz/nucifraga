//! The program as it is run.

use std::path::Path;
use std::process::Command;

#[test]
fn ops_1_1_the_program_ends_with_its_code_and_writes_its_answer() {
    let folder = std::env::temp_dir().join(format!("nucifraga-verify-run-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let run = |arguments: &[&str]| {
        let mut program = Command::new(env!("CARGO_BIN_EXE_nucifraga-verify"));
        program
            .args(arguments)
            .env("LC_ALL", "")
            .env_remove("LC_MESSAGES")
            .env("LANG", "es_VE.UTF-8");
        let ended = program.output().unwrap();
        assert!(ended.stderr.is_empty());
        (
            ended.status.code(),
            String::from_utf8(ended.stdout).unwrap(),
        )
    };
    let (code, text) = run(&[]);
    assert!(
        code == Some(2) && text.starts_with("NUC_DEL_COMMAND Esta orden") && text.ends_with('\n')
    );
    let kid = "UDDReOZl1ipXAfp9wYsm13sDBMK5og--QWdBjzuf6o4";
    let (code, text) = run(&["--key", kid, "--outside", folder.to_str().unwrap()]);
    assert!(code == Some(0) && text.starts_with("Aquí todavía no hay registro."));
    let (code, text) = run(&["--key", kid, "--storage", folder.to_str().unwrap()]);
    assert!(code == Some(5) && text.starts_with("NUC_STO_DAMAGED"));
    std::fs::remove_dir(&folder).unwrap();
}

/// It is one file that needs no other. That it is among the files of a version is proved where they are made.
#[test]
fn del_1_2_the_program_runs_alone_in_a_folder_without_anything_else() {
    let name = format!("nucifraga-verify-alone-{}", std::process::id());
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let alone = folder.join(format!("alone{}", std::env::consts::EXE_SUFFIX));
    std::fs::hard_link(env!("CARGO_BIN_EXE_nucifraga-verify"), &alone).unwrap();
    let mut program = Command::new(&alone);
    let ended = program
        .current_dir(&folder)
        .args(["--language", "en"])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(ended.status.code(), Some(2));
    assert!(
        ended
            .stdout
            .starts_with(b"NUC_DEL_COMMAND This command needs one folder")
    );
}
