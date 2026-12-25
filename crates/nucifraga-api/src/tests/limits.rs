//! What is sent has a limit of size and of time (THR-4.5).

use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::time::{Instant, sleep};

use super::invented::{Client, asked, door, get};
use crate::LARGEST_BODY;

const SECOND: Duration = Duration::from_secs(1);

/// A request with these heads, and what each one takes with its `: ` and its end.
fn with_heads(count: usize, value: usize) -> String {
    let mut request = "GET /healthz HTTP/1.1\r\nHost: a\r\n".to_owned();
    // That of the address is one of them.
    for number in 1..count {
        request.push_str(&format!("h{number:03}: {}\r\n", "a".repeat(value)));
    }
    request + "\r\n"
}

/// Refused before there is a request: only the state, and the connection is closed.
async fn refused(request: &str, state: u16) {
    let mut client = Client::of(door());
    client.send(request).await;
    let answer = client.answer().await;
    assert_eq!(answer.state, state);
    assert_eq!(answer.names(), ["connection", "content-length", "date"]);
    assert_eq!(answer.head("connection"), Some("close"));
    assert!(answer.body.is_empty());
    assert!(client.is_closed().await);
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_an_address_over_its_limit_is_refused() {
    let longest = format!("/{}", "a".repeat(8 * 1024 - 1));
    assert_eq!(asked(door(), &get(&longest)).await.state, 404);
    refused(&get(&format!("{longest}a")), 414).await;
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_heads_over_their_limits_are_refused() {
    assert_eq!(asked(door(), &with_heads(100, 1)).await.state, 200);
    refused(&with_heads(101, 1), 431).await;
    // 31 of 1 KiB, with four letters of the name and four of what goes around; that of the address, which has 9; and the rest.
    let rest = format!("\r\nx: {}\r\n\r\n", "a".repeat(1010));
    let whole = with_heads(32, 1024 - 8).replace("\r\n\r\n", &rest);
    assert_eq!(asked(door(), &whole).await.state, 200);
    let over = whole.replacen(": a", ": aa", 1);
    refused(&over, 431).await;
    // Both at their limits.
    let both = whole.replace("/healthz", &format!("/{}", "a".repeat(8191)));
    assert_eq!(asked(door(), &both).await.state, 404);
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_a_broken_first_line_is_refused() {
    for request in [
        "GET\r\n\r\n",
        "GET /healthz\r\n\r\n",
        "GET /healthz HTTP/3.0\r\n\r\n",
        "GET /healthz HTTP/1.1\r\nno colon\r\n\r\n",
        "G\0T /healthz HTTP/1.1\r\n\r\n",
        "GET /healthz HTTP/1.1\r\nContent-Length: -1\r\n\r\n",
        "\u{16}\u{3}\u{1}\u{2}\0\u{1}\0",
    ] {
        refused(request, 400).await;
    }
}

/// How many bytes the door takes of who sends without an end.
async fn taken(beginning: &str, more: &[u8]) -> (Client, usize) {
    let mut client = Client::of(door());
    client.send(beginning).await;
    let mut sent = beginning.len();
    while client.stream.write_all(more).await.is_ok() {
        sent = sent.saturating_add(more.len());
        assert!(sent < 4 << 20, "it reads without an end");
    }
    (client, sent)
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_what_has_no_end_is_refused_before_it_is_read_whole() {
    for (beginning, more) in [
        ("GET /", &[b'a'; 100][..]),
        ("GET / HTTP/1.1\r\nHost: a\r\n", b"a: b\r\n"),
    ] {
        let (mut client, sent) = taken(beginning, more).await;
        assert!(sent < 100 * 1024, "{sent}");
        assert_eq!(client.answer().await.state, 431);
    }
    let beginning = "POST / HTTP/1.1\r\nHost: a\r\nTransfer-Encoding: chunked\r\n\r\n";
    let chunk = [b"400\r\n".as_slice(), &[b'a'; 1024], b"\r\n"].concat();
    let (mut client, sent) = taken(beginning, &chunk).await;
    assert!(sent < (1 << 20) + 100 * 1024, "{sent}");
    let answer = client.answer().await;
    assert_eq!(answer.state, 413);
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_a_body_that_says_that_it_is_too_large_is_not_read() {
    let mut client = Client::of(door());
    let length = LARGEST_BODY + 1;
    for expects in ["", "Expect: 100-continue\r\n"] {
        client = Client::of(door());
        client
            .send(&format!(
                "POST / HTTP/1.1\r\nHost: a\r\nContent-Length: {length}\r\n{expects}\r\n"
            ))
            .await;
        let answer = client.answer().await;
        assert_eq!(answer.state, 413);
        assert_eq!(answer.head("connection"), Some("close"));
        assert_eq!(answer.head("x-request-id").map(str::len), Some(32));
        assert_eq!(answer.error().code.as_str(), "NUC_LIM_TOO_LARGE");
        assert!(client.is_closed().await);
    }
    client.served.await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_a_body_at_its_limit_is_received_and_another_request_follows() {
    let body = "a".repeat(1 << 20);
    for head in [
        format!("Content-Length: {LARGEST_BODY}\r\n\r\n{body}"),
        format!("Transfer-Encoding: chunked\r\n\r\n100000\r\n{body}\r\n0\r\n\r\n"),
    ] {
        let mut client = Client::of(door());
        client
            .send(&format!("POST / HTTP/1.1\r\nHost: a\r\n{head}"))
            .await;
        assert_eq!(client.answer().await.state, 404);
        client.send(&get("/healthz")).await;
        assert_eq!(client.answer().await.state, 200);
    }
}

/// Of a request that says two lengths, whoever is in the middle could understand another one.
#[tokio::test(start_paused = true)]
async fn thr_4_5_a_body_with_two_lengths_never_hides_another_request() {
    for heads in [
        "Content-Length: 5\r\nContent-Length: 6",
        "Transfer-Encoding: chunked, identity",
        "Transfer-Encoding: identity",
        "Content-Length: +5",
        "Content-Length: 18446744073709551616",
    ] {
        refused(
            &format!("POST / HTTP/1.1\r\nHost: a\r\n{heads}\r\n\r\n"),
            400,
        )
        .await;
    }
}

/// How long the door waits, with the clock of the test, until it closes without an answer.
async fn closed_after(mut client: Client) -> u64 {
    let since = Instant::now();
    assert!(client.is_closed().await);
    client.served.await.unwrap();
    since.elapsed().as_secs()
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_the_first_heads_have_ten_seconds() {
    assert_eq!(closed_after(Client::of(door())).await, 10);
    let mut half = Client::of(door());
    half.send("GET /healthz HTTP/1.1\r\nHost").await;
    assert_eq!(closed_after(half).await, 10);
}

/// Letter by letter, the first ones and those of another request that follows.
#[tokio::test(start_paused = true)]
async fn thr_4_5_whoever_sends_the_heads_slowly_has_ten_seconds_for_all_of_them() {
    for follows in [false, true] {
        let mut client = Client::of(door());
        if follows {
            client.send(&get("/healthz")).await;
            assert_eq!(client.answer().await.state, 200);
            sleep(30 * SECOND).await;
        }
        let since = Instant::now();
        while client.stream.write_all(b"G").await.is_ok() {
            sleep(SECOND).await;
            assert!(since.elapsed() < 12 * SECOND);
        }
        assert!(since.elapsed() >= 10 * SECOND);
        assert!(client.is_closed().await);
    }
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_a_connection_that_says_nothing_after_its_answer_is_closed_after_sixty() {
    let mut client = Client::of(door());
    for _ in 0..5 {
        client.send(&get("/healthz")).await;
        assert_eq!(client.answer().await.state, 200);
        // However long it has lasted, whoever goes on asking is answered.
        sleep(59 * SECOND).await;
    }
    client.send(&get("/healthz")).await;
    assert_eq!(client.answer().await.state, 200);
    assert_eq!(closed_after(client).await, 60);
}

/// Its answers fill what there is between both, and nothing else comes or goes.
#[tokio::test(start_paused = true)]
async fn thr_4_5_whoever_asks_and_never_reads_is_closed() {
    let mut client = Client::of(door());
    let since = Instant::now();
    let request = get("/healthz");
    while client.stream.write_all(request.as_bytes()).await.is_ok() {}
    client.served.await.unwrap();
    assert!(since.elapsed() <= 60 * SECOND);
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_a_body_that_does_not_arrive_in_thirty_seconds_is_408() {
    let mut client = Client::of(door());
    let since = Instant::now();
    client
        .send("POST / HTTP/1.1\r\nHost: a\r\nContent-Length: 1000\r\n\r\n")
        .await;
    while client.stream.write_all(b"a").await.is_ok() {
        sleep(SECOND).await;
        assert!(since.elapsed() < 32 * SECOND);
    }
    assert!(since.elapsed() >= 30 * SECOND);
    let answer = client.answer().await;
    assert_eq!(answer.state, 408);
    assert_eq!(answer.names(), ["connection", "content-length", "date"]);
    assert!(client.is_closed().await);
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_a_body_whose_form_is_broken_is_400() {
    for body in [
        "zz\r\nab\r\n",
        "2\r\nabc\r\n",
        "2;\n",
        "ffffffffffffffffff\r\n",
    ] {
        let head = "POST / HTTP/1.1\r\nHost: a\r\nTransfer-Encoding: chunked";
        refused(&format!("{head}\r\n\r\n{body}"), 400).await;
    }
}

#[tokio::test(start_paused = true)]
async fn thr_4_5_a_body_that_is_cut_has_nobody_to_answer() {
    for body in [
        "Content-Length: 5\r\n\r\nabc",
        "Transfer-Encoding: chunked\r\n\r\n5\r\nab",
        "Transfer-Encoding: chunked\r\n\r\n5",
    ] {
        let mut client = Client::of(door());
        client
            .send(&format!("POST / HTTP/1.1\r\nHost: a\r\n{body}"))
            .await;
        client.stream.shutdown().await.unwrap();
        assert!(client.is_closed().await, "{body}");
        client.served.await.unwrap();
    }
}

#[tokio::test(start_paused = true)]
async fn api_1_8_a_request_of_http_1_1_has_one_host() {
    for heads in ["", "Host: a\r\nHost: a\r\n", "Host: a\r\nHost: b\r\n"] {
        refused(&format!("GET /healthz HTTP/1.1\r\n{heads}\r\n"), 400).await;
    }
    let mut old = Client::of(door());
    old.send("GET /healthz HTTP/1.0\r\n\r\n").await;
    let mut said = String::new();
    tokio::io::AsyncReadExt::read_to_string(&mut old.stream, &mut said)
        .await
        .unwrap();
    assert!(said.starts_with("HTTP/1.0 200 "), "{said}");
}
