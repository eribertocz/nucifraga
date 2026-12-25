//! The closed list of routes (API-1.2). A route says a state or a code, and never writes what a person reads.

use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use nucifraga_contracts::Code;

use crate::connections::Served;

/// The code of an error. `receive` writes its answer, which is the same for every route.
struct Refused(Code);

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        let mut answer = Response::default();
        answer.extensions_mut().insert(self.0);
        answer
    }
}

/// With `any`, because another method is the same as an address that does not exist, and the library would say with `Allow`
/// that it does.
pub(crate) fn routes(served: Arc<Served>) -> Router {
    Router::new()
        .route("/healthz", any(healthz))
        .route("/readyz", any(readyz))
        .fallback(async || Refused(Code::ApiRoute))
        .with_state(served)
}

/// It answers, so it is alive.
async fn healthz(method: Method) -> Result<StatusCode, Refused> {
    only_get(&method)?;
    Ok(StatusCode::OK)
}

/// Whether it can serve.
async fn readyz(State(served): State<Arc<Served>>, method: Method) -> Result<StatusCode, Refused> {
    only_get(&method)?;
    Ok(if served.door.readiness.is_ready().await {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    })
}

/// `HEAD` is answered as `GET`, and the library takes its body away.
fn only_get(method: &Method) -> Result<(), Refused> {
    if matches!(*method, Method::GET | Method::HEAD) {
        Ok(())
    } else {
        Err(Refused(Code::ApiRoute))
    }
}
