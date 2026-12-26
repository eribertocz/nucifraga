use super::{Sent, each, in_order};
use crate::problem::Problem;

const FILES: [&str; 5] = [
    "nucifraga-0.1.0-linux-arm64.tar.gz",
    "nucifraga-0.1.0-release.json",
    "nucifraga-0.1.0-release.json.sigstore.json",
    "nucifraga-0.1.0-sha256sums.txt",
    "nucifraga-0.1.0-windows-x86-64.zip",
];

fn ordered() -> Vec<String> {
    in_order(FILES.map(str::to_owned).to_vec(), "0.1.0").unwrap()
}

#[test]
fn cin_2_1_the_sheet_goes_last_and_its_signature_before_it() {
    let ordered = ordered();
    assert_eq!(ordered, [FILES[0], FILES[3], FILES[4], FILES[2], FILES[1]]);
    for missing in [FILES[1], FILES[2]] {
        let mut files = FILES.map(str::to_owned).to_vec();
        files.retain(|file| file != missing);
        assert!(in_order(files, "0.1.0").is_err(), "{missing}");
    }
}

#[test]
fn cin_2_1_what_is_cut_says_what_is_there_and_never_leaves_the_sheet() {
    let files = ordered();
    for cut in 0..=files.len() {
        let mut sent = Vec::new();
        let refused = each(&files, |one| {
            if sent.len() == cut {
                return Err(Problem::new("the host", "no answer"));
            }
            sent.push(match one {
                Sent::Image => "the image".to_owned(),
                Sent::File(name) => name.to_owned(),
            });
            Ok(())
        });
        let refused = refused.unwrap_err().to_string();
        let there = if cut == 0 {
            "nothing".to_owned()
        } else {
            sent.join(", ")
        };
        assert!(
            refused.contains(&format!("Already there: {there}.\n")),
            "{refused}"
        );
        assert!(refused.contains("not used again"));
        assert!(!sent.iter().any(|name| name == FILES[1]));
        assert!(cut == 0 || sent[0] == "the image");
    }
    assert!(each(&files, |_| Ok(())).is_ok());
}
