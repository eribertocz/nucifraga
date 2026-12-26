//! The orders of the guide are pasted, sometimes twice and sometimes in the wrong computer: they stop at the first one that
//! fails, and write over nothing (DEL-5.1).

use crate::tests::invented::this_repository;

const LANGUAGES: [&str; 2] = ["en", "es"];
const PAGES: [&str; 5] = [
    "backup.md",
    "install.md",
    "problems.md",
    "upgrade.md",
    "withdraw.md",
];

const SHELL_BEGINS: &str = "(\n  set -ex\n";
const POWERSHELL_BEGINS: &str = "& {\n  $ErrorActionPreference = 'Stop'\n";

/// The program in use is the only thing that is replaced, by the upgrade and by going back, because each one looks first at
/// which version is there: the second time it is another one, and it stops.
const PROGRAMS: [&str; 2] = ["/usr/local/bin/nucifraga", "$folder\\nucifraga.exe"];
const LOOKS_AT_THE_VERSION: [&str; 2] = [
    "test \"$(/usr/local/bin/nucifraga version)\" = ",
    "if ((& \"$folder\\nucifraga.exe\" version) -ne ",
];

/// A block that is pasted, with its lines without the spaces of the page.
struct Block {
    place: String,
    language: String,
    text: String,
}

fn blocks() -> Vec<Block> {
    let mut blocks = Vec::new();
    for language in LANGUAGES {
        for page in PAGES {
            let place = format!("docs/{language}/{page}");
            let content = this_repository().read(&place).unwrap();
            let mut inside: Option<Block> = None;
            for line in content.lines() {
                let trimmed = line.trim_start();
                if let Some(kind) = trimmed.strip_prefix("```") {
                    if let Some(block) = inside.take() {
                        blocks.push(block);
                    } else {
                        inside = Some(Block {
                            place: place.clone(),
                            language: kind.to_owned(),
                            text: String::new(),
                        });
                    }
                } else if let Some(block) = &mut inside {
                    // Those inside a list have three spaces before.
                    let line = line
                        .strip_prefix("   ")
                        .filter(|_| {
                            line.starts_with("     ")
                                || line.starts_with("   (")
                                || line.starts_with("   )")
                        })
                        .unwrap_or(line);
                    block.text.push_str(line);
                    block.text.push('\n');
                }
            }
        }
    }
    assert!(blocks.len() > 40, "{}", blocks.len());
    blocks
}

/// The orders of a block, one in each line, without what only opens and closes it.
fn orders(text: &str) -> Vec<String> {
    let joined = text.replace("\\\n", " ");
    let around = [
        "(",
        ")",
        "& {",
        "}",
        "set -ex",
        "$ErrorActionPreference = 'Stop'",
    ];
    joined
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !around.contains(line))
        .map(str::to_owned)
        .collect()
}

/// What an order writes in, if it is one that would replace what is there. `Err` if it is never admitted.
fn writes_in(order: &str) -> Result<Option<String>, &'static str> {
    let words: Vec<&str> = order.split_whitespace().collect();
    let has = |word: &str| words.contains(&word);
    // Changes the owner and the permissions of a folder that is there.
    if has("install") && has("-d") {
        return Err("`install -d`");
    }
    if order.contains("-Force") || has("Set-Content") || has("Out-File") || has("tee") {
        return Err("it always writes over");
    }
    if order.contains(" > ") && !order.contains("set -C; ") {
        return Err("`>` without `set -C`");
    }
    // It goes on after a file that is there, whatever the block says, so its folder is always a new one.
    if has("Expand-Archive") {
        let stops = order.ends_with(" -ErrorAction Stop");
        let folder = words.get(2).map(|folder| format!("{folder}/anything"));
        return if stops {
            Ok(folder)
        } else {
            Err("it goes on when it fails")
        };
    }
    let copies = ["cp", "mv", "install", "Copy-Item", "Move-Item"];
    if !copies.iter().any(|word| has(word)) || order.starts_with("test ") {
        return Ok(None);
    }
    let quote = order
        .chars()
        .last()
        .filter(|last| ['"', '\''].contains(last));
    let last = match quote {
        Some(quote) => order.trim_end_matches(quote).rsplit(quote).next(),
        None => words.last().copied(),
    };
    Ok(last.map(str::to_owned))
}

/// Whether an order before makes the place where it writes, or stops if something is there.
fn is_guarded(before: &[String], target: &str) -> bool {
    let folder = target
        .rsplit_once(['/', '\\'])
        .map_or("", |(folder, _)| folder);
    before.iter().any(|order| {
        let ends =
            |path: &str| !path.is_empty() && order.trim_end_matches(['\'', '"']).ends_with(path);
        let makes = order.contains("mkdir ") || order.starts_with("New-Item -ItemType Directory ");
        // `mkdir -p` says nothing of what is there.
        (makes && !order.contains(" -p ") && (ends(folder) || ends(target)))
            || *order == format!("test ! -e {target}")
            || order.starts_with(&format!("if (Test-Path \"{target}\") {{ throw "))
            || (PROGRAMS.contains(&target)
                && LOOKS_AT_THE_VERSION
                    .iter()
                    .any(|looks| order.starts_with(looks)))
    })
}

/// What is wrong in the orders of a block.
fn faults(text: &str) -> Vec<String> {
    let orders = orders(text);
    let mut faults = Vec::new();
    for (at, order) in orders.iter().enumerate() {
        match writes_in(order) {
            Ok(Some(target)) if !is_guarded(&orders[..at], &target) => {
                faults.push(format!("{order}: it may write over {target}"));
            }
            Err(reason) => faults.push(format!("{order}: {reason}")),
            Ok(_) => {}
        }
    }
    faults
}

#[test]
fn del_5_1_no_order_of_the_guide_writes_over_what_there_is() {
    for block in blocks().iter().filter(|block| block.language != "toml") {
        assert_eq!(faults(&block.text), [""; 0], "{}", block.place);
    }
}

#[test]
fn del_5_1_a_block_of_the_guide_stops_at_the_first_order_that_fails() {
    for block in blocks() {
        let several = orders(&block.text).len() > 1;
        let stops = match block.language.as_str() {
            "sh" => block.text.starts_with(SHELL_BEGINS) && block.text.ends_with("\n)\n"),
            "powershell" => block.text.starts_with(POWERSHELL_BEGINS),
            // A configuration, and the line of `cron`.
            "toml" | "" => true,
            other => panic!("{}: {other}", block.place),
        };
        // One that only defines a name does nothing, and those that measure a disk write in a folder that is empty.
        let does_nothing = ["in_container() {", "perl -e '", "$times = foreach "];
        let does_nothing = does_nothing
            .iter()
            .any(|begins| block.text.starts_with(begins));
        assert!(
            !several || stops || does_nothing,
            "{}:\n{}",
            block.place,
            block.text
        );
    }
}

/// The programs of Windows do not stop the block by themselves.
#[test]
fn del_5_1_in_windows_a_program_that_fails_stops_the_block() {
    for block in blocks()
        .iter()
        .filter(|block| block.language == "powershell")
    {
        let orders = orders(&block.text);
        for (at, order) in orders.iter().enumerate() {
            let is_a_program = order.starts_with("& \"") || order.starts_with("icacls ");
            let next = orders.get(at + 1);
            let is_looked_at =
                next.is_none_or(|next| next.starts_with("if ($LASTEXITCODE) { throw "));
            assert!(!is_a_program || is_looked_at, "{}: {order}", block.place);
        }
    }
}

#[test]
fn del_5_1_an_upgrade_ends_with_the_version_that_is_left() {
    for language in LANGUAGES {
        let place = format!("docs/{language}/upgrade.md");
        let blocks = blocks();
        let blocks: Vec<_> = blocks.iter().filter(|block| block.place == place).collect();
        // The image of the new version is brought apart, from the registry or from its file, before anything is touched.
        let (bring, change): (Vec<_>, Vec<_>) = blocks.into_iter().partition(|block| {
            ["docker pull ", "skopeo copy "]
                .iter()
                .any(|one| block.text.contains(one))
        });
        assert_eq!((bring.len(), change.len()), (2, 8));
        for block in change {
            assert!(
                orders(&block.text).last().unwrap().ends_with(" version"),
                "{}",
                block.text
            );
        }
    }
}

#[test]
fn del_5_1_the_forms_that_write_over_are_recognised() {
    for wrong in [
        "sudo cp storage.key /etc/nucifraga/keys/storage.key",
        "sudo mv a/audit.key /etc/nucifraga/keys/audit.key",
        "sudo mkdir -p /etc/nucifraga/keys\nsudo cp storage.key /etc/nucifraga/keys/storage.key",
        "test ! -e /etc/other\nsudo install -m 644 a /etc/systemd/system/a",
        "sudo install -m 755 new/nucifraga /usr/local/bin/nucifraga",
        "sudo install -d -o 65532 /etc/nucifraga",
        "sudo sh -c 'umask 077; echo later > /etc/nucifraga/client.secret'",
        "Copy-Item \"$folder\\nucifraga.exe\" \"$folder\\nucifraga-0.1.0.exe\"",
        "Expand-Archive -Force a.zip a",
        "New-Item -ItemType Directory a\nExpand-Archive a.zip a",
        "Expand-Archive a.zip a -ErrorAction Stop",
        "Set-Content 'C:\\ProgramData\\Nucifraga\\client.secret' later",
    ] {
        assert_eq!(faults(wrong).len(), 1, "{wrong}");
    }
}
