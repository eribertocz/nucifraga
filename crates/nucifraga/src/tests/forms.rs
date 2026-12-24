use super::folder::{Folder, REQUIRED, complete, faults, with};

#[test]
fn cfg_1_2_an_address_has_only_its_parts() {
    let folder = Folder::new();
    let address = |address: &str| {
        let file = REQUIRED.replace("https://nucifraga.example.com", address);
        faults(&folder, &file).is_empty()
    };
    for right in [
        "https://a",
        "https://a-b.example.com:443",
        "https://192.0.2.7",
        "https://[2001:db8::1]:8443",
        "http://localhost:47403",
    ] {
        assert!(address(right), "{right}");
    }
    for wrong in [
        "",
        "https://",
        "https://:443",
        "https://a:",
        "https://a:0",
        "https://a:65536",
        "https://a:+80",
        "https://a b",
        "https://a/b",
        "https://a?b",
        "https://a#b",
        "https://person@a",
        "https://[::1",
        "https://[localhost]",
        "https://a\\\\b",
        "HTTPS://a",
        "ftp://a",
        "http://localhost",
        "http://127.0.0.1:80",
        "http://localhost.example.com:80",
        "https://a..b",
    ] {
        assert!(!address(wrong), "{wrong}");
    }
}

#[test]
fn cfg_1_2_a_path_of_an_address_has_no_person_nor_question() {
    let folder = Folder::new();
    let module = |path: &str| {
        let line = format!("ceyx = {{ address = 'https://a.b/{path}' }}");
        faults(&folder, &with("modules", &line)).is_empty()
    };
    assert!(module("") && module("c/d-e_f~g%20h"));
    for wrong in ["a@b", "a\\b", "a?b", "a#b", "a b", "á"] {
        assert!(!module(wrong), "{wrong}");
    }
}

#[test]
fn cfg_3_1_what_goes_inside_each_table_has_its_form() {
    let folder = Folder::new();
    let price = "A figure in text, such as \"0.25\"";
    for (from, to, key, admitted) in [
        (
            "acting = \"auto\"",
            "acting = \"none\"",
            "identity.issuers[1].acting",
            "auto, exchange or resource",
        ),
        (
            "id = \"company\"",
            "id = \"\"",
            "identity.issuers[1].id",
            "A text that is not empty",
        ),
        (
            "[\"openid\", \"offline_access\"]",
            "[\"openid\", 5]",
            "identity.issuers[1].scopes",
            "A list of texts, none of them empty",
        ),
        (
            "\"https://id.example.com\"",
            "\"http://id.example.com\"",
            "identity.issuers[1].issuer",
            "An https address; or http://localhost with its port, only on this computer",
        ),
        (
            "\"author-auditor\"",
            "\"owner\"",
            "identity.role_mapping.ornis-author-auditor",
            "reader, author, administrator, auditor, reader-auditor, author-auditor or administrator-auditor",
        ),
        (
            "outside = false",
            "outside = 0",
            "models[1].outside",
            "true or false",
        ),
        (
            "\"chat-completions\"  ",
            "\"chat\"  ",
            "models[1].format",
            "chat-completions or messages",
        ),
        (
            "input_per_million = \"0\"",
            "input_per_million = \"-1\"",
            "models[1].price.input_per_million",
            price,
        ),
        (
            "input_per_million = \"0\"",
            "input_per_million = \"1,5\"",
            "models[1].price.input_per_million",
            price,
        ),
        (
            "currency = \"EUR\"",
            "currency = \"euro\"",
            "models[1].price.currency",
            "Three capital letters, such as EUR",
        ),
        (
            "[limits]\n",
            "[limits]\nmoney_per_month = { currency = \"EUR\", amount = \"0.00\" }\n",
            "limits.money_per_month.amount",
            "A figure in text, greater than 0, such as \"200\"",
        ),
    ] {
        let file = complete().replacen(from, to, 1);
        assert_ne!(file, complete(), "{key}");
        assert_eq!(
            faults(&folder, &file),
            [format!(
                "The value of {key} is not valid. It admits this: {admitted}."
            )]
        );
    }
    for empty in ["models = []", "models = [5]", "models = 5"] {
        let said = faults(&folder, &with("", empty));
        assert!(said[0].starts_with("The value of models"), "{said:?}");
    }
}
