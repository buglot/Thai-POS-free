//! Runs `health::check`, the code behind `pos-server healthcheck`, against real servers on 127.0.0.1.
//!
//! Each test opens its own port. Port 0 asks the system for a free one.
//!
//! OK cases check that a running server passes. NG cases check that a missing or wrong server fails.

use std::net::SocketAddr;

use axum::Router;
use axum::routing::get;
use pos_server::health;
use tokio::net::TcpListener;

/// Serves `router` on a free port in the background and returns the port's address.
async fn start(router: Router) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("the system has a free port");
    let address = listener.local_addr().expect("a bound socket has an address");
    tokio::spawn(async move {
        axum::serve(listener, router).await.expect("the test server runs");
    });
    address
}

/// OK: the real server passes the check.
#[tokio::test]
async fn ok_running_server_passes() {
    let address = start(pos_server::app()).await;

    assert_eq!(health::check(address).await, Ok(()));
}

/// NG: nothing listens on the port. The check fails and says where it called.
#[tokio::test]
async fn ng_no_server_fails() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("the system has a free port");
    let address = listener.local_addr().expect("a bound socket has an address");
    drop(listener);

    let message = health::check(address).await.expect_err("nothing listens");
    assert!(message.contains(&address.to_string()), "{message}");
}

/// NG: a server without `/healthz` answers 404. The check fails and shows the status line.
#[tokio::test]
async fn ng_status_other_than_200_fails() {
    let address = start(Router::new()).await;

    let message = health::check(address).await.expect_err("404 is not healthy");
    assert!(message.contains("404"), "{message}");
}

/// NG: a server that takes the connection and never answers fails the check after the timeout.
#[tokio::test]
async fn ng_silent_server_fails_after_the_timeout() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("the system has a free port");
    let address = listener.local_addr().expect("a bound socket has an address");

    let message = health::check(address).await.expect_err("no answer is not healthy");
    assert!(message.contains("did not answer"), "{message}");
    drop(listener);
}

/// OK: a server that answers slowly but within the timeout passes.
#[tokio::test]
async fn ok_slow_server_within_the_timeout_passes() {
    async fn slow() -> &'static str {
        tokio::time::sleep(health::TIMEOUT / 4).await;
        "ok"
    }
    let address = start(Router::new().route(health::PATH, get(slow))).await;

    assert_eq!(health::check(address).await, Ok(()));
}
