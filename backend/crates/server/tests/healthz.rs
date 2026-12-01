//! Sends requests to `app()` without a network and reads the answers.
//!
//! OK cases check the right answer. NG cases check that a wrong request is refused,
//! and that the refusal has a trace ID too.

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::response::Response;
use tower::ServiceExt;

async fn send(method: Method, path: &str) -> Response {
    let request = Request::builder().method(method).uri(path).body(Body::empty()).expect("the test request is valid");
    pos_server::app().oneshot(request).await.expect("a router always answers")
}

/// True when the answer has an `x-trace-id` header of 32 lowercase hex digits.
fn has_trace_id(response: &Response) -> bool {
    let Some(value) = response.headers().get("x-trace-id") else {
        return false;
    };
    let Ok(text) = value.to_str() else {
        return false;
    };
    let mut hex = text.len() == 32;
    for byte in text.bytes() {
        if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte) {
            hex = false;
        }
    }
    hex
}

/// OK: `GET /healthz` answers 200 with `{"status":"ok"}` and a trace ID.
#[tokio::test]
async fn ok_healthz_says_ok() {
    let response = send(Method::GET, "/healthz").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(has_trace_id(&response), "{:?}", response.headers());
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.expect("the body can be read");
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("the body is JSON");
    assert_eq!(body, serde_json::json!({ "status": "ok" }));
}

/// NG: a path the server does not know answers 404, and still has a trace ID.
#[tokio::test]
async fn ng_unknown_path_is_404_with_a_trace_id() {
    let response = send(Method::GET, "/nothing-here").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(has_trace_id(&response), "{:?}", response.headers());
}

/// NG: `/healthz` takes only GET. A POST answers 405, and still has a trace ID.
#[tokio::test]
async fn ng_post_to_healthz_is_405_with_a_trace_id() {
    let response = send(Method::POST, "/healthz").await;

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert!(has_trace_id(&response), "{:?}", response.headers());
}
