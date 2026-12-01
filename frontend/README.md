# Frontend

React, TypeScript and Vite. The design is in [`docs/design/frontend.md`](../docs/design/frontend.md).

## Run

Start the server first (see `compose.yaml` or `cargo run -p pos-server` in `backend/`). Then:

```sh
npm ci
npm run dev
```

Open the address Vite prints. `/healthz` goes to the server on port 8080.

## Check

```sh
npm run typecheck
npm run lint
npm test
```

## Add a text

1. Add the key and the English text to `en` in `src/i18n/text.ts`.
2. `npm run typecheck` now fails until the Thai table has the key too.
3. Use it with `t('your.key')` from `useLanguage()`.
