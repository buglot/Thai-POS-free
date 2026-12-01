# The Thai POS server as a container image.
#
# Stage 1 builds the binary. The Rust version in FROM must match rust-toolchain.toml. CI checks it.
# Only the Rust files are copied. rust-toolchain.toml stays out, so rustup does not download
# rustfmt and clippy inside the build. They are not needed to build.
# Stage 2 holds only the binary and the C library it needs. No compiler, no shell, no curl.
#
# Both stages are Debian 12 (bookworm), so the binary finds the glibc it was built against.

FROM rust:1.99.1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
RUN cargo build --locked --release --bin pos-server

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/pos-server /usr/local/bin/pos-server

ENV POS_BIND=0.0.0.0:8080
EXPOSE 8080

# 65532 is the user `nonroot` of distroless images. A number lets CI and Kubernetes see it is not 0 (root).
USER 65532:65532

# The image has no curl, so the binary checks itself. See `healthcheck` in crates/server/src/main.rs.
# While the server starts, Docker checks every second. After that, every 10 seconds.
HEALTHCHECK --interval=10s --timeout=3s --start-period=10s --start-interval=1s --retries=3 \
  CMD ["/usr/local/bin/pos-server", "healthcheck"]

ENTRYPOINT ["/usr/local/bin/pos-server"]
