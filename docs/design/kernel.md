# Kernel crate: class diagram

The `pos-kernel` crate holds what every service shares. Today that is the trace ID and the error format.
Read this page first when you come back to the code. Then read the file named in each box.

Rule: a pull request that adds or changes a public type in `pos-kernel` updates this page in the same pull request.

## All types

Rust has no classes. Each box is a `struct`, an `enum`, or a module with free functions.
A `+` marks something public, a `-` something private. An underline marks something that belongs to the type, not to one value.

```mermaid
classDiagram
  direction LR

  class trace {
    <<module, trace.rs>>
    +str RESPONSE_HEADER = x-trace-id$
    -TraceId CURRENT, one per tokio task$
    +middleware(Request, Next)$ Response
    +current()$ TraceId
    -fresh()$ TraceId
    -from_traceparent(header)$ Option~TraceId~
    -for_request(HeaderMap)$ TraceId
    -is_lower_hex(text, len)$ bool
    -is_all_zero(text)$ bool
  }

  class TraceId {
    <<struct, pos-domain trace_id.rs>>
    -String 32 hex digits, the tuple field .0
    +parse(text: &str)$ Option~TraceId~
    +to_string() String
  }

  class ErrorCode {
    <<enum, error.rs>>
    Invalid
    Internal
    -status() StatusCode
  }

  class AppError {
    <<struct, error.rs>>
    -ErrorCode code
    -String message
    +new(code, message)$ AppError
    +into_response() Response
  }

  class ErrorBody {
    <<struct, error.rs>>
    -ErrorCode code
    -String message
    -String trace_id
  }

  trace *-- TraceId : CURRENT holds one per request
  trace ..> TraceId : middleware makes
  AppError *-- ErrorCode : code
  AppError ..> ErrorBody : into_response writes
  ErrorBody *-- ErrorCode : code
  AppError ..> trace : into_response reads current()
```

The same diagram as a picture, for places that cannot draw Mermaid, such as a pull request description: [`kernel-classes.png`](kernel-classes.png). When you change the diagram above, render the picture again.

| Arrow | Meaning |
| --- | --- |
| `*--` | Is made of, or holds. `AppError` holds an `ErrorCode`. |
| `..>` | Uses. `AppError::into_response` reads the current trace ID and writes an `ErrorBody`. |

## Types in one line each

| Type | File | What it is | Rule it keeps |
| --- | --- | --- | --- |
| `trace` module | `trace.rs` | The middleware and the task-local `CURRENT` | Add the middleware last, so it wraps every route. |
| `TraceId` | `pos-domain`, `trace_id.rs` | 32 lowercase hex digits, not all `0` | Only `TraceId::parse` makes one. The kernel re-exports it as `trace::TraceId`, so an item move and the request log share one type. |
| `ErrorCode` | `error.rs` | `invalid` (422) or `internal` (500) | The frontend has Thai and English text for each code. A story adds the codes it needs. |
| `AppError` | `error.rs` | What a handler returns when it refuses or fails | An `internal` error keeps its detail in the log, never in the body. |
| `ErrorBody` | `error.rs` | The JSON the browser reads: `code`, `message`, `trace_id` | Private. Only `AppError` writes it. |

## One request, start to end

```mermaid
sequenceDiagram
  participant B as Browser
  participant M as trace::middleware
  participant H as Handler
  participant L as Log

  B->>M: request, maybe with traceparent
  M->>M: for_request: reuse a valid traceparent, else fresh()
  M->>M: set CURRENT for this task, open the log span
  M->>H: next.run(request)
  alt handler succeeds
    H-->>M: Ok(response)
  else handler refuses or fails
    H->>H: Err(AppError).into_response()
    H->>L: internal: the detail. invalid: the code and message
    H-->>M: status and ErrorBody with trace::current()
  end
  M->>L: "request done", status, route, trace_id
  M-->>B: response with x-trace-id header
```

The trace ID in the `x-trace-id` header, in the error body and in every log line of the request is the same ID.

## Not here yet

| Part | Comes with |
| --- | --- |
| More error codes, such as `bad_login` | The story that needs each one, such as US-001 |
| Sign-in, audit and live events | US-001, US-021, US-010 |
