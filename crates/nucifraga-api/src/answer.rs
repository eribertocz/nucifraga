//! What an error is in HTTP: the class decides the state (ERR-1.8), and the body is `nucifraga.error` (ERR-1.9).

use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, RETRY_AFTER};
use axum::http::{HeaderValue, Response, StatusCode};
use nucifraga_contracts::types::error_1::{Error, ErrorRetry};
use nucifraga_contracts::types::shared::Class;
use nucifraga_contracts::{Code, Identifier, Shape, Text};

use crate::{Texts, Told};

/// The seconds after which it is worth asking again, when something is not available.
const SECONDS_UNAVAILABLE: u64 = 5;

/// The answer of an error. Nothing, if the program has no text for it, or not one that the contract admits.
pub(crate) fn error(
    texts: &dyn Texts,
    code: Code,
    request: &Identifier,
    languages: Option<&str>,
) -> Option<Response<Body>> {
    let body = document(code, request, texts.told(code, request, languages)?)?;
    let mut answer = Response::new(Body::from(body.to_json().canonical()));
    *answer.status_mut() = match code {
        Code::LimTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        _ => status(code.class()),
    };
    let heads = answer.headers_mut();
    heads.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    // What is left of a limit will be said by the first code of that class: this version has none.
    if code.class() == Class::Unavailable {
        heads.insert(RETRY_AFTER, SECONDS_UNAVAILABLE.into());
    }
    Some(answer)
}

fn document(code: Code, request: &Identifier, told: Told) -> Option<Error> {
    Some(Error {
        class: code.class(),
        code: code.text(),
        contract_version: Text::ours("1.0.0").ok()?,
        did_not_happen: Text::ours(&told.did_not_happen).ok()?,
        message: Text::ours(&told.message).ok()?,
        module: None,
        request_id: request.clone(),
        retry: retry(code.class()),
        what_to_do: Text::ours(&told.what_to_do).ok()?,
    })
}

/// The state of every error of a class. That something is too large has its own.
pub(crate) fn status(class: Class) -> StatusCode {
    match class {
        Class::Invalid => StatusCode::BAD_REQUEST,
        Class::NotSignedIn => StatusCode::UNAUTHORIZED,
        Class::NotAllowed => StatusCode::FORBIDDEN,
        Class::NotFound => StatusCode::NOT_FOUND,
        Class::Conflict => StatusCode::CONFLICT,
        Class::Limit => StatusCode::TOO_MANY_REQUESTS,
        Class::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        Class::RefusedByModel => StatusCode::UNPROCESSABLE_ENTITY,
        Class::Internal => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// Whether it is worth asking for the same again.
pub(crate) fn retry(class: Class) -> ErrorRetry {
    match class {
        Class::Limit | Class::NotSignedIn | Class::Conflict => ErrorRetry::After,
        Class::Unavailable | Class::Internal => ErrorRetry::Yes,
        Class::Invalid | Class::NotAllowed | Class::NotFound | Class::RefusedByModel => {
            ErrorRetry::No
        }
    }
}
