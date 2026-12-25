//! What every request goes through before its route, and every answer after it (API-1.8, THR-4.5).

use std::error::Error;
use std::fmt;
use std::io::{self, ErrorKind};
use std::pin::Pin;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::header::{ACCEPT_LANGUAGE, CONNECTION, HOST};
use axum::http::request::Parts;
use axum::http::{HeaderName, HeaderValue, Request, Response, StatusCode, Version};
use hyper::body::{Body as _, Incoming};
use hyper::service::Service;
use hyper_util::service::TowerToHyperService;
use nucifraga_contracts::{Code, Identifier};
use nucifraga_ports::Randomness;
use tokio::time::timeout;
use tracing::Instrument;

use crate::Door;
use crate::answer::error;
use crate::trace::trace_of;

/// The most heads of a request.
pub(crate) const MOST_HEADS: usize = 100;
/// The bytes of all of them, as they are sent.
const LARGEST_HEADS: usize = 32 * 1024;
/// The bytes of its address.
const LONGEST_ADDRESS: usize = 8 * 1024;
/// Until where it is read to know which of the two passes its limit: both, and what goes around them in the first line.
pub(crate) const LONGEST_HEAD: usize = LARGEST_HEADS + LONGEST_ADDRESS + 256;

/// The bytes of a body (LIM-3.2).
pub const LARGEST_BODY: u64 = 1 << 20;
const LONGEST_BODY: Duration = Duration::from_secs(30);

pub(crate) const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

/// There is no answer, and the connection is closed: the body was cut, and nobody waits for one, or the program cannot answer.
#[derive(Debug)]
pub(crate) struct Unanswered;

impl fmt::Display for Unanswered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("unanswered")
    }
}

impl Error for Unanswered {}

/// Answers a request.
///
/// # Errors
///
/// The connection has to be closed without an answer.
pub(crate) async fn receive(
    door: &Door,
    routes: &TowerToHyperService<Router>,
    request: Request<Incoming>,
) -> Result<Response<Body>, Unanswered> {
    if let Some(refused) = refused(&request) {
        return Ok(only(refused));
    }
    let (head, mut body) = request.into_parts();
    let fits = match timeout(LONGEST_BODY, fits(&mut body)).await {
        Ok(Ok(fits)) => fits,
        Ok(Err(failure)) if is_broken(&failure) => return Ok(only(StatusCode::BAD_REQUEST)),
        Ok(Err(_)) => return Err(Unanswered),
        Err(_) => return Ok(only(StatusCode::REQUEST_TIMEOUT)),
    };
    let id = identifier(&*door.randomness).ok_or(Unanswered)?;
    let trace = trace_of(&head.headers);
    let span = tracing::info_span!("request", request_id = id.as_str(), trace_id = trace);
    let answered = answered(door, routes, head, fits, &id).instrument(span);
    let mut answer = answered.await?;
    let id = HeaderValue::from_str(id.as_str()).map_err(|_| Unanswered)?;
    answer.headers_mut().insert(REQUEST_ID, id);
    Ok(answer)
}

/// The answer of a request that is whole. `fits` is whether its body did.
async fn answered(
    door: &Door,
    routes: &TowerToHyperService<Router>,
    head: Parts,
    fits: bool,
    id: &Identifier,
) -> Result<Response<Body>, Unanswered> {
    let languages = head.headers.get(ACCEPT_LANGUAGE).cloned();
    let error = |code| {
        let languages = languages.as_ref().and_then(|one| one.to_str().ok());
        error(&*door.texts, code, id, languages).ok_or(Unanswered)
    };
    if !fits {
        return error(Code::LimTooLarge).map(and_close);
    }
    let Ok(answer) = routes.call(Request::from_parts(head, Body::empty())).await;
    // A route says only the code.
    match answer.extensions().get() {
        Some(code) => error(*code),
        None => Ok(answer),
    }
}

/// Why it is refused before there is a request (API-1.8).
fn refused(request: &Request<Incoming>) -> Option<StatusCode> {
    let (address, heads) = (request.uri(), request.headers());
    // `: ` and the end of the line.
    let around = 4_usize;
    let sizes = heads.iter().map(|(name, value)| {
        let name = name.as_str().len();
        name.saturating_add(value.len()).saturating_add(around)
    });
    if address.to_string().len() > LONGEST_ADDRESS {
        Some(StatusCode::URI_TOO_LONG)
    } else if sizes.sum::<usize>() > LARGEST_HEADS {
        Some(StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE)
    } else if request.version() == Version::HTTP_11 && heads.get_all(HOST).iter().count() != 1 {
        Some(StatusCode::BAD_REQUEST)
    } else {
        None
    }
}

/// Whether the body is under its limit. Of one that says that it is larger, nothing is read. No route has a use for it yet, so
/// nothing of it is kept.
///
/// # Errors
///
/// It was cut, or it is not written as HTTP says.
async fn fits(body: &mut Incoming) -> Result<bool, hyper::Error> {
    let mut left = LARGEST_BODY;
    if body.size_hint().lower() > left {
        return Ok(false);
    }
    while let Some(part) = std::future::poll_fn(|task| Pin::new(&mut *body).poll_frame(task)).await
    {
        let part = part?;
        let length = part.data_ref().map_or(0, |data| data.len());
        match u64::try_from(length).map(|length| left.checked_sub(length)) {
            Ok(Some(rest)) => left = rest,
            _ => return Ok(false),
        }
    }
    Ok(true)
}

/// Whether a body is not written as HTTP says. If it is not that, it was cut.
fn is_broken(failure: &hyper::Error) -> bool {
    let reason = failure.source().and_then(|reason| reason.downcast_ref());
    let kind = reason.map(io::Error::kind);
    matches!(kind, Some(ErrorKind::InvalidData | ErrorKind::InvalidInput))
}

/// An answer with only its state, of what never came to be a request.
fn only(state: StatusCode) -> Response<Body> {
    let mut answer = Response::new(Body::empty());
    *answer.status_mut() = state;
    and_close(answer)
}

/// 32 hexadecimal digits. Nothing, if the system gives no random bytes.
fn identifier(randomness: &dyn Randomness) -> Option<Identifier> {
    let mut random = [0; 16];
    randomness.fill(&mut random).ok()?;
    let digits: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    Identifier::as_it_came(digits).ok()
}

/// No other request follows this one in its connection.
pub(crate) fn and_close(mut answer: Response<Body>) -> Response<Body> {
    let close = HeaderValue::from_static("close");
    answer.headers_mut().insert(CONNECTION, close);
    answer
}
