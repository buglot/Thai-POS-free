# Thai POS Free

A free point-of-sale system for Thai shops, in Thai and English.

Code arrives one issue and one pull request at a time. The plan is in [`docs/architecture.md`](docs/architecture.md) and [`docs/stories/backlog.md`](docs/stories/backlog.md).

## Tech stack

**Docker · GitHub Actions · React · TypeScript · Vite · Rust · axum · Postgres · SeaORM · Caddy**

The plan column is what the phase 1 plan chose in #1. The now column is what `main` has today.

| Part | Plan (#1) | Now on `main` | Status |
| --- | --- | --- | --- |
| Screens | React, TypeScript, Vite | React 19.3, TypeScript 6.0, Vite 8.4 | Built (T-10) |
| Thai and English | Every text in Thai and English | Typed text tables. A missing translation fails the build. | Built (T-10) |
| Font | Not named | Noto Sans Thai, served with the app | Built (T-10) |
| Screen tests | Vitest and Testing Library | Vitest 5.1 and Testing Library | Built (T-10) |
| Backend | Rust with axum | Rust 1.99.1 (2024 edition), axum 0.8, tokio 1 | Built (T-02, T-09) |
| Logs and trace ID | W3C `traceparent` on every request | `tracing`, `x-trace-id` header, ID shown on screen | Built (T-07) |
| Database | Postgres, SQLite for tests and one-computer shops | None yet | Planned (T-08) |
| ORM | SeaORM | None yet | Planned (T-08) |
| API contract | OpenAPI from the Rust code, TypeScript types from OpenAPI | None yet | Planned (with the first API story, US-001) |
| Delivery | Docker Compose | Docker image without a shell, runs as non-root, Compose with one service | Built (T-09) |
| HTTPS | Caddy, also on a local network | None yet | Moved: planned for T-09, not done there. Comes with serving the app from Docker. |
| Content security policy | Strict, against script injection | None yet | Moved: planned for T-09, not done there. Comes with Caddy. |
| CI | Fails on a failing test, a lint or bad formatting | GitHub Actions: `backend` (fmt, clippy, tests, `cargo audit`, Docker run) and `frontend` (tsc, lint, tests, build, `npm audit`) | Built (T-02, T-09, T-10) |
| Whole-product tests | Playwright on a desktop and a phone size | None yet | Planned (with the first full screen, US-001) |
| Diagrams | Mermaid | Class diagrams in `docs/design/`, UI kit in `docs/ux/kit/` | Built |

### Why not Next.js or MySQL

- **Vite, not Next.js.** The app is one page behind a sign-in that talks to the Rust server. Next.js adds a Node server for server rendering and search engines, and a POS needs neither.
- **Postgres, not MySQL.** SeaORM supports both, and SQLite stays for tests and one-computer shops either way. Postgres runs a migration in one transaction, so a failed upgrade leaves the shop's data as it was, and it refuses bad data that MySQL may store quietly in its default modes. Nothing uses the database yet, so this is the cheapest time to change it.
