use super::folder::{Folder, REQUIRED, faults, with};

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
