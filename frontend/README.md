# Frontend

React, TypeScript and Next.js, built as a static export in `out/`. Tests run with Vitest. The design is in [`docs/design/frontend.md`](../docs/design/frontend.md).

## Run

Start the server first (see `compose.yaml` or `cargo run -p pos-server` in `backend/`). Then:

```sh
npm ci
npm run dev
```

Open the address Next.js prints. `/healthz` goes to the server on port 8080.

`npm run build` writes the static export to `out/`. It needs no Node server.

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
