//! Settings the server reads from environment variables.
//!
//! | Variable   | Default        | Meaning                                  |
//! | ---------- | -------------- | ---------------------------------------- |
//! | `POS_BIND` | `0.0.0.0:8080` | The IP address and port the server listens on |
//! | `RUST_LOG` | `info`         | Which log lines to write. `main.rs` reads it. |
//!
//! `0.0.0.0` means every network card. A shop computer and a Docker container both need that,
//! so a phone on the shop Wi-Fi can reach the server.
//!
//! Types in this file:
//!
//! | Type         | Why                                                                     |
//! | ------------ | ----------------------------------------------------------------------- |
//! | `SocketAddr` | An IP address and a port. Parsing into it refuses a wrong value at start. |
//! | `VarError`   | What `std::env::var` returns when the variable is not set or not UTF-8. |

use std::env::VarError;
use std::net::SocketAddr;

pub const BIND_VARIABLE: &str = "POS_BIND";
pub const DEFAULT_BIND: &str = "0.0.0.0:8080";

/// Turns the value of `POS_BIND` into an address.
///
/// Pass `std::env::var(BIND_VARIABLE)`. A missing variable gives the default.
/// A value that is not an IP address and a port is refused with a message for the person who set it.
pub fn bind_address(value: Result<String, VarError>) -> Result<SocketAddr, String> {
    let text = match value {
        Ok(text) => text,
        Err(VarError::NotPresent) => DEFAULT_BIND.to_owned(),
        Err(VarError::NotUnicode(_)) => {
            return Err(format!("{BIND_VARIABLE} is not UTF-8 text. Set it like {DEFAULT_BIND}."));
        }
    };
    match text.parse::<SocketAddr>() {
        Ok(address) => Ok(address),
        Err(_) => Err(format!("{BIND_VARIABLE}={text:?} is not an IP address and a port. Set it like {DEFAULT_BIND}.")),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::*;

    /// OK: without `POS_BIND` the server listens on every network card, port 8080.
    #[test]
    fn ok_missing_variable_gives_the_default() {
        let address = bind_address(Err(VarError::NotPresent)).expect("the default is valid");
        assert_eq!(address.to_string(), "0.0.0.0:8080");
    }

    /// OK: an IPv4 or IPv6 address with a port is used as it is.
    #[test]
    fn ok_ip_and_port_are_used() {
        let good_values = ["127.0.0.1:3000", "192.168.1.20:8080", "[::]:8080", "[::1]:9000"];
        for good in good_values {
            let address = bind_address(Ok(good.to_owned())).expect("each value is an IP address and a port");
            assert_eq!(address.to_string(), good);
        }
    }

    /// NG: a value that is not an IP address and a port is refused, and the message names the variable.
    #[test]
    fn ng_wrong_value_is_refused() {
        let bad_values = [
            "",
            "8080",
            "0.0.0.0",
            // A host name. The server needs an IP address.
            "localhost:8080",
            "0.0.0.0:99999",
            "0.0.0.0:http",
            " 0.0.0.0:8080",
            "::1:8080",
        ];
        for bad in bad_values {
            let message = bind_address(Ok(bad.to_owned())).expect_err(bad);
            assert!(message.contains("POS_BIND"), "{bad:?}: {message}");
        }
    }

    /// NG: a value that is not UTF-8 is refused.
    #[test]
    fn ng_value_that_is_not_utf8_is_refused() {
        let message = bind_address(Err(VarError::NotUnicode(OsString::from("x")))).expect_err("not UTF-8");
        assert!(message.contains("POS_BIND"), "{message}");
    }
}
