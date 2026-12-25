//! What is answered (API-1.8, ERR-1.8, ERR-1.9).

use std::path::Path;
use std::sync::Arc;

use nucifraga_contracts::types::error_1::{Error, ErrorRetry};
use nucifraga_contracts::types::shared::Class;
use nucifraga_contracts::{Code, Identifier, Shape, Word};
use nucifraga_ports::{NoRandomness, Randomness};

use super::invented::{Client, Ready, asked, door, get};
use crate::answer::{error, retry, status};
use crate::{Door, Texts, Told};

/// The table of the rule: the class, its states, and what goes in `Retry-After`.
fn table() -> Vec<(Class, String, bool)> {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/behavior/errors.md");
    let page = std::fs::read_to_string(page).unwrap();
    let rows = page.lines().filter_map(|line| line.strip_prefix("| `"));
    rows.map(|row| {
        let (name, row) = row.split_once("` | ").unwrap();
        let class = Class::ALL.iter().find(|class| class.word() == name);
        let state = row.get(..3).unwrap().to_owned();
        (*class.unwrap(), state, row.contains("`Retry-After`"))
    })
    .collect()
}

#[test]
fn err_1_8_each_class_has_the_state_of_the_table() {
    let table = table();
    assert_eq!(table.len(), Class::ALL.len());
    for (class, state, _) in &table {
        assert_eq!(status(*class).as_str(), state, "{class:?}");
        let expected = match class {
            Class::Limit | Class::NotSignedIn | Class::Conflict => ErrorRetry::After,
            Class::Unavailable | Class::Internal => ErrorRetry::Yes,
            _ => ErrorRetry::No,
        };
        assert_eq!(retry(*class), expected, "{class:?}");
    }
}

/// Every code, although today no route gives most of them.
#[tokio::test]
async fn err_1_9_the_answer_of_every_code_is_a_document_of_the_contract() {
    let table = table();
    let id = Identifier::ours("a").unwrap();
    for code in Code::ALL {
        let answer = error(&*door().texts, *code, &id, Some("es")).unwrap();
        let class = code.class();
        // What is left of a limit is of the first code that has one, and then this says so.
        assert_ne!(class, Class::Limit, "it needs its `Retry-After`");
        let (_, state, waits) = table.iter().find(|(one, ..)| *one == class).unwrap();
        let state = match code {
            Code::LimTooLarge => "413",
            _ => state,
        };
        assert_eq!(answer.status().as_str(), state, "{code:?}");
        let wait = answer.headers().get("retry-after");
        assert_eq!(
            wait.map(|wait| wait.to_str().unwrap()),
            waits.then_some("5")
        );
        let body = axum::body::to_bytes(answer.into_body(), 10_000)
            .await
            .unwrap();
        let body = Error::read(&body).unwrap();
        assert_eq!(body.code.as_str(), code.word());
        assert_eq!(body.class, class);
        assert_eq!(body.retry, retry(class));
        assert_eq!(body.request_id, id);
        assert_eq!(body.message.as_str(), format!("{code:?}"));
        assert_eq!(body.did_not_happen.as_str(), "es");
        assert_eq!(body.what_to_do.as_str(), "a");
        assert_eq!(body.module, None);
    }
}

#[tokio::test(start_paused = true)]
async fn api_1_8_the_answers_of_health_have_only_the_number_of_the_request_and_the_date() {
    for (is_ready, path, state) in [
        (true, "/healthz", 200),
        (false, "/healthz", 200),
        (true, "/readyz", 200),
        (false, "/readyz", 503),
        (false, "/readyz?a=b", 503),
    ] {
        let door = Door {
            readiness: Arc::new(Ready(is_ready.into())),
            ..door()
        };
        let answer = asked(door, &get(path)).await;
        assert_eq!(answer.state, state, "{path}");
        assert_eq!(answer.names(), ["content-length", "date", "x-request-id"]);
        assert_eq!(answer.head("content-length"), Some("0"));
    }
}

#[tokio::test(start_paused = true)]
async fn api_1_8_any_other_address_or_method_does_not_exist() {
    for request in [
        "GET / HTTP/1.1",
        "GET /healthz/ HTTP/1.1",
        "GET //healthz HTTP/1.1",
        "GET /HEALTHZ HTTP/1.1",
        "GET /v1/missions HTTP/1.1",
        "GET /../healthz HTTP/1.1",
        "GET /%68ealthz HTTP/1.1",
        "POST /healthz HTTP/1.1",
        "OPTIONS /readyz HTTP/1.1",
        "OPTIONS * HTTP/1.1",
        "BREW /healthz HTTP/1.1",
        "CONNECT localhost:80 HTTP/1.1",
    ] {
        let answer = asked(door(), &format!("{request}\r\nHost: localhost\r\n\r\n")).await;
        assert_eq!(answer.state, 404, "{request}");
        let heads = ["content-length", "content-type", "date", "x-request-id"];
        assert_eq!(answer.names(), heads, "{request}");
        let error = answer.error();
        assert_eq!(error.code.as_str(), "NUC_API_ROUTE");
        let id = answer.head("x-request-id");
        assert_eq!(id, Some(error.request_id.as_str()));
        assert_eq!(id, Some(error.what_to_do.as_str()));
        assert_eq!(error.did_not_happen.as_str(), "no language");
    }
}

#[tokio::test(start_paused = true)]
async fn api_1_8_head_is_answered_as_get_without_its_body() {
    for (path, state) in [("/healthz", "200"), ("/readyz", "200"), ("/a", "404")] {
        let mut client = Client::of(door());
        let heads = "Host: localhost\r\nConnection: close";
        client
            .send(&format!("HEAD {path} HTTP/1.1\r\n{heads}\r\n\r\n"))
            .await;
        let mut said = String::new();
        tokio::io::AsyncReadExt::read_to_string(&mut client.stream, &mut said)
            .await
            .unwrap();
        assert!(said.starts_with(&format!("HTTP/1.1 {state} ")), "{said}");
        assert!(said.ends_with("\r\n\r\n"), "{said}");
        assert!(said.contains("x-request-id: "), "{said}");
    }
}

#[tokio::test(start_paused = true)]
async fn api_1_8_each_request_has_its_own_number_and_never_that_of_whoever_asks() {
    let mut client = Client::of(door());
    let mut seen = Vec::new();
    for _ in 0..3 {
        client
            .send("GET /healthz HTTP/1.1\r\nHost: a\r\nX-Request-Id: mine\r\n\r\n")
            .await;
        let answer = client.answer().await;
        let id = answer.head("x-request-id").unwrap().to_owned();
        assert_eq!(id.len(), 32);
        assert!(!seen.contains(&id));
        seen.push(id);
    }
}

/// The languages arrive as they came, and one that is not text is as none.
#[tokio::test(start_paused = true)]
async fn txt_1_1_the_texts_know_the_languages_that_were_asked_for() {
    let request = "GET / HTTP/1.1\r\nHost: a\r\nAccept-Language: es-ES, en;q=0.5\r\n\r\n";
    let error = asked(door(), request).await.error();
    assert_eq!(error.did_not_happen.as_str(), "es-ES, en;q=0.5");
    let mut client = Client::of(door());
    let request = b"GET / HTTP/1.1\r\nHost: a\r\nAccept-Language: \xff\r\n\r\n";
    tokio::io::AsyncWriteExt::write_all(&mut client.stream, request)
        .await
        .unwrap();
    let error = client.answer().await.error();
    assert_eq!(error.did_not_happen.as_str(), "no language");
}

/// Without a text.
struct Mute;

impl Texts for Mute {
    fn told(&self, _: Code, _: &Identifier, _: Option<&str>) -> Option<Told> {
        None
    }
}

struct Never;

impl Randomness for Never {
    fn fill(&self, _: &mut [u8]) -> Result<(), NoRandomness> {
        Err(NoRandomness)
    }
}

#[tokio::test(start_paused = true)]
async fn eng_1_4_an_answer_that_cannot_be_written_whole_is_not_written() {
    let mute = Door {
        texts: Arc::new(Mute),
        ..door()
    };
    let never = Door {
        randomness: Box::new(Never),
        ..door()
    };
    for (door, path) in [(mute, "/"), (never, "/healthz")] {
        let mut client = Client::of(door);
        client.send(&get(path)).await;
        assert!(client.is_closed().await);
        client.served.await.unwrap();
    }
}
