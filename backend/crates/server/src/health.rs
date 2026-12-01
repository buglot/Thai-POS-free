//! The health check, from both sides.
//!
//! The server side is the route `GET /healthz`. It answers 200 with `{"status":"ok"}` while the server runs.
//!
//! The client side is `check`, behind the command `pos-server healthcheck`. Docker runs it inside the
//! container every few seconds. The image has no shell and no curl, so the server binary calls itself.
//! It sends one plain HTTP/1.1 request over TCP and accepts only status 200.
//!
//! Types in this file:
//!
//! | Type          | Holds                          | Why                                                        |
//! | ------------- | ------------------------------ | ---------------------------------------------------------- |
//! | `Health`      | `status`, today always `ok`    | The JSON body of `/healthz`                                |
//! | `SocketAddr`  | An IP address and a port       | Where `check` connects                                     |
//! | `TcpStream`   | One open TCP connection        | `check` writes the request and reads the answer on it      |
//! | `Duration`    | A length of time               | `check` gives up after `TIMEOUT`, so a stuck server fails the check |

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use axum::Json;
use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub const PATH: &str = "/healthz";

/// Docker waits 3 seconds for the command. `check` gives up a little sooner and says why.
pub const TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Serialize)]
pub struct Health {
    status: &'static str,
}

pub async fn healthz() -> Json<Health> {
    Json(Health { status: "ok" })
}

/// The address `check` calls for a server that listens on `bind`.
///
/// `0.0.0.0` and `[::]` mean "listen on every card". Nothing can connect to them,
/// so `check` calls the loopback address of the same kind instead.
pub fn probe_address(bind: SocketAddr) -> SocketAddr {
    let ip = bind.ip();
    if !ip.is_unspecified() {
        return bind;
    }
    let loopback = match ip {
        IpAddr::V4(_) => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(_) => IpAddr::V6(Ipv6Addr::LOCALHOST),
    };
    SocketAddr::new(loopback, bind.port())
}

/// Calls `GET /healthz` at `address`. `Ok` only when the answer is status 200 within `TIMEOUT`.
pub async fn check(address: SocketAddr) -> Result<(), String> {
    match tokio::time::timeout(TIMEOUT, status_line(address)).await {
        Ok(Ok(line)) => {
            if line.starts_with("HTTP/1.1 200 ") {
                Ok(())
            } else {
                Err(format!("{PATH} at {address} answered {line:?}"))
            }
        }
        Ok(Err(error)) => Err(format!("{PATH} at {address} failed: {error}")),
        Err(_) => Err(format!("{PATH} at {address} did not answer within {TIMEOUT:?}")),
    }
}

/// Sends the request and returns the first line of the answer, such as `HTTP/1.1 200 OK`.
///
/// `Connection: close` makes the server close the connection after the answer,
/// so reading to the end stops.
async fn status_line(address: SocketAddr) -> std::io::Result<String> {
    let mut stream = TcpStream::connect(address).await?;
    let request = format!("GET {PATH} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await?;

    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await?;
    let text = String::from_utf8_lossy(&answer);
    let mut first_line = "";
    if let Some(line) = text.lines().next() {
        first_line = line;
    }
    Ok(first_line.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(text: &str) -> SocketAddr {
        text.parse().expect("each test address is valid")
    }

    /// OK: "every card" binds are called on loopback, with the same port.
    #[test]
    fn ok_unspecified_bind_is_called_on_loopback() {
        assert_eq!(probe_address(address("0.0.0.0:8080")), address("127.0.0.1:8080"));
        assert_eq!(probe_address(address("[::]:9000")), address("[::1]:9000"));
    }

    /// OK: a bind to one address is called on that address.
    #[test]
    fn ok_specific_bind_is_called_as_it_is() {
        assert_eq!(probe_address(address("192.168.1.20:8080")), address("192.168.1.20:8080"));
        assert_eq!(probe_address(address("127.0.0.1:3000")), address("127.0.0.1:3000"));
    }
}
