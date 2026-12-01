# Server crate: class diagram

The `pos-server` crate is the program that runs the Thai POS. Today it answers one route, `GET /healthz`.
Read this page first when you come back to the code. Then read the file named in each box.

Rule: a pull request that adds or changes a type or a module in `pos-server` updates this page in the same pull request.

## All types

Rust has no classes. Each box is a `struct` or a module with free functions.
A `+` marks something public, a `-` something private. An underline marks something that belongs to the module, not to one value.

```mermaid
classDiagram
  direction LR

  class main {
    <<module, main.rs>>
    +main()$ ExitCode
    -start_log()$
    -serve(SocketAddr)$ ExitCode
    -healthcheck(SocketAddr)$ ExitCode
  }

  class pos_server {
    <<module, lib.rs>>
    +app()$ Router
  }

  class config {
    <<module, config.rs>>
    +str BIND_VARIABLE = POS_BIND$
    +str DEFAULT_BIND = 0.0.0.0:8080$
    +bind_address(Result~String, VarError~)$ Result~SocketAddr, String~
  }

  class health {
    <<module, health.rs>>
    +str PATH = /healthz$
    +Duration TIMEOUT = 2 s$
    +healthz()$ Json~Health~
    +probe_address(SocketAddr)$ SocketAddr
    +check(SocketAddr)$ Result~Unit, String~
    -status_line(SocketAddr)$ io Result~String~
  }

  class Health {
    <<struct, health.rs>>
    -str status = ok
  }

  class shutdown {
    <<module, shutdown.rs>>
    +signal()$
    -ctrl_c()$
    -terminate()$
  }

  class trace {
    <<module, pos_kernel trace.rs>>
    +middleware(Request, Next)$ Response
  }

  main ..> config : reads POS_BIND
  main ..> pos_server : serves app()
  main ..> shutdown : stops on signal()
  main ..> health : healthcheck calls check()
  pos_server ..> health : routes /healthz
  pos_server ..> trace : wraps every route
  health ..> Health : healthz writes
```

The same diagram as a picture, for places that cannot draw Mermaid, such as a pull request description: `server-classes.png`, when the lead renders it. When you change the diagram above, render the picture again.

| Arrow | Meaning |
| --- | --- |
| `..>` | Uses. `app` adds `trace::middleware` to every route. |

## Types and modules in one line each

| Item | File | What it is | Rule it keeps |
| --- | --- | --- | --- |
| `main` | `main.rs` | Starts the log, reads `POS_BIND`, runs the server or the health check | A wrong `POS_BIND` stops the program with exit code 1 and a message. |
| `app` | `lib.rs` | Every route, wrapped by `trace::middleware` | The middleware is added last, so every answer, a 404 too, has `x-trace-id`. |
| `config` | `config.rs` | Turns `POS_BIND` into a `SocketAddr` | Missing gives `0.0.0.0:8080`. Anything that is not an IP address and a port is refused. |
| `health` | `health.rs` | The `/healthz` route and the `check` that calls it | `check` passes only on status 200 within 2 seconds. |
| `Health` | `health.rs` | The JSON body `{"status":"ok"}` | Only `healthz` writes it. |
| `shutdown` | `shutdown.rs` | Waits for Ctrl+C, or SIGTERM on Unix | If one signal cannot be watched, it waits for the other. It never stops the server by mistake. |
| `trace` | `pos_kernel` | The trace ID middleware, see [kernel.md](kernel.md) | The server never bypasses it. |

## Start, one request, shutdown

```mermaid
sequenceDiagram
  participant D as Docker or a person
  participant S as main
  participant A as app with trace::middleware
  participant B as Browser
  participant L as Log

  D->>S: start pos-server
  S->>S: start_log from RUST_LOG, else info
  S->>S: config::bind_address(POS_BIND)
  alt POS_BIND is wrong
    S->>L: error, what to set
    S-->>D: exit code 1
  else POS_BIND is an IP address and a port
    S->>S: TcpListener::bind
    S->>L: listening on 0.0.0.0:8080
  end

  B->>A: GET /healthz
  A->>A: trace ID from traceparent, else fresh
  A->>L: request done, status 200, trace_id
  A-->>B: 200 {"status":"ok"}, x-trace-id header

  D->>S: SIGTERM (docker stop) or Ctrl+C
  S->>S: shutdown::signal ends, axum takes no new requests
  S->>S: open requests finish
  S->>L: stopped
  S-->>D: exit code 0
```

## The health check inside the container

The image has no shell and no curl. Docker runs `pos-server healthcheck` inside the container.
That command reads the same `POS_BIND`, turns `0.0.0.0` into `127.0.0.1` with `probe_address`,
and sends `GET /healthz` over a plain TCP connection. Status 200 gives exit code 0. Anything else gives 1.
Each check goes through the trace middleware, so it writes one `request done` log line, like any request.

| File | What it holds |
| --- | --- |
| `backend/Dockerfile` | Build stage `rust:1.99.1-slim-bookworm`. Run stage `distroless/cc-debian12:nonroot`, user 65532, `HEALTHCHECK`. |
| `compose.yaml` | The service `server`, port 8080, `restart: unless-stopped`. It uses the health check of the Dockerfile. |
| `.github/workflows/backend.yml`, job `docker` | Builds, waits for healthy, checks `/healthz`, the user, and a clean stop on SIGTERM |

## Not here yet

| Part | Comes with |
| --- | --- |
| The database and its connection pool | T-08 |
| The API routes of each story | Each story, such as US-001 |
