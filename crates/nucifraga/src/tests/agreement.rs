use super::folder::{Folder, REQUIRED, complete, faults, with};

const HTTP: &str = "Without a certificate it listens only on this computer: use https and a certificate, or put 127.0.0.1 in server.listen_address.";

#[test]
fn cfg_1_2_a_certificate_and_its_key_go_together() {
    let folder = Folder::new();
    let line = |name: &str, file: &str| format!("{name} = \"/etc/nucifraga/{file}\"");
    let certificate = line("tls_certificate", "tls.crt");
    let key = line("tls_key", "tls.key");
    let both = "Give both the certificate and its key, or neither.";
    assert_eq!(
        faults(&folder, &with("server", &certificate)),
        [format!(
            "server.tls_certificate and server.tls_key do not agree. {both}"
        )]
    );
    assert_eq!(
        faults(&folder, &with("server", &key)),
        [format!(
            "server.tls_key and server.tls_certificate do not agree. {both}"
        )]
    );
    let outside = format!("{certificate}\n{key}\nlisten_address = \"0.0.0.0\"");
    assert_eq!(faults(&folder, &with("server", &outside)), [""; 0]);
}

#[test]
fn cfg_1_2_without_a_certificate_it_listens_only_on_this_computer() {
    let folder = Folder::new();
    for inside in ["127.0.0.1", "127.8.8.8", "::1"] {
        let line = format!("listen_address = \"{inside}\"");
        assert_eq!(faults(&folder, &with("server", &line)), [""; 0], "{inside}");
    }
    for outside in ["0.0.0.0", "::", "192.0.2.7"] {
        let line = format!("listen_address = \"{outside}\"");
        assert_eq!(
            faults(&folder, &with("server", &line)),
            [format!(
                "server.listen_address and server.tls_certificate do not agree. {HTTP}"
            )]
        );
    }
}

#[test]
fn cfg_1_2_an_address_without_https_is_only_of_this_computer() {
    let folder = Folder::new();
    let local = REQUIRED
        .replace("https://nucifraga.example.com", "http://localhost:47403")
        .replace("https://id.example.com", "http://localhost:8080/realm");
    assert_eq!(faults(&folder, &local), [""; 0]);
    let outside = "[server]\nlisten_address = \"0.0.0.0\"\ntls_certificate = \"/etc/nucifraga/tls.crt\"\ntls_key = \"/etc/nucifraga/tls.key\"\n";
    let said = faults(&folder, &local.replace("[server]\n", outside));
    let disagree = |key: &str| format!("{key} and server.listen_address do not agree. {HTTP}");
    assert_eq!(
        said,
        [
            disagree("server.address"),
            disagree("identity.issuers[1].issuer")
        ]
    );
}

#[test]
fn cfg_1_2_the_mode_of_later_is_refused_with_its_version() {
    let folder = Folder::new();
    let local = "[identity]\nmode = \"local\"\n";
    let without_issuers = REQUIRED.split("[[identity").next().unwrap();
    assert_eq!(
        faults(&folder, &format!("{without_issuers}{local}")),
        ["identity.mode does not work yet in this version, 0.1.0. Use provider, or version 0.11."]
    );
}

#[test]
fn cfg_1_2_the_time_without_use_is_not_longer_than_the_longest_one() {
    let folder = Folder::new();
    let times = |idle: &str, longest: &str| {
        let lines = format!("idle = \"{idle}\"\nlongest = \"{longest}\"");
        faults(&folder, &with("sessions", &lines))
    };
    assert_eq!(times("60m", "1h"), [""; 0]);
    assert_eq!(
        times("61m", "1h"),
        [
            "sessions.idle and sessions.longest do not agree. The time without use cannot be longer than the longest one of a session."
        ]
    );
    // What is out of its limits already has its error.
    assert_eq!(times("9h", "8h").len(), 1);
}

#[test]
fn cfg_1_2_no_issuer_and_no_model_repeats_its_name() {
    let folder = Folder::new();
    let issuers = REQUIRED.split_once("[[identity.issuers]]").unwrap().1;
    let file = format!("{REQUIRED}[[identity.issuers]]{issuers}");
    let disagree = |one: &str, other: &str| {
        [format!(
            "{one} and {other} do not agree. They are the same, and each one needs its own name."
        )]
    };
    assert_eq!(
        faults(&folder, &file),
        disagree("identity.issuers[2].id", "identity.issuers[1].id")
    );
    let other = file.replacen("\"company\"", "\"other\"", 1);
    assert_eq!(faults(&folder, &other), [""; 0]);
    let model = |name: &str| {
        format!(
            "[[models]]\nname = \"{name}\"\naddress = \"http://a.b\"\nformat = \"messages\"\noutside = false\n"
        )
    };
    let limits = "[limits]\ntokens_per_day = 1000\n";
    let models = format!(
        "{REQUIRED}{}{}{}{limits}",
        model("a"),
        model("b"),
        model("a")
    );
    assert_eq!(
        faults(&folder, &models),
        disagree("models[3].name", "models[1].name")
    );
}

#[test]
fn cfg_1_2_a_model_of_outside_has_https() {
    let folder = Folder::new();
    let file = complete().replace("outside = false", "outside = true");
    assert_eq!(
        faults(&folder, &file),
        [
            "models[1].address and models[1].outside do not agree. A model that is outside needs an https address."
        ]
    );
    let https = file.replace("http://127.0.0.1:8000", "https://a.b");
    assert_eq!(faults(&folder, &https), [""; 0]);
}
