# Frontend: class diagram

The React app in `frontend/`. Today it is the app shell: a language button and the server status.
Read this page first when you come back to the code. Then read the file named in each box.

Rule: a pull request that adds or changes a type, a component or a text key in `frontend/src` updates this page in the same pull request.

## All types and components

TypeScript has classes, but this app uses none. Each box is a type, a React component, or a module with functions.
A `+` marks something exported, a `-` something private to its file.

```mermaid
classDiagram
  direction LR

  class main {
    <<module, main.tsx>>
    starts App in the root element with the real fetch
  }

  class App {
    <<component, App.tsx>>
    +fetchFn Fetch
    -health Health
    checks the server once when it opens
  }

  class HealthText {
    <<component, App.tsx>>
    -health Health
    shows checking, up or down, and the trace ID
  }

  class LanguageProvider {
    <<component, language.tsx>>
    +store LangStore = browserStore
    -lang Lang, saved or th
    sets the page lang attribute
  }

  class LangStore {
    <<type, saved-language.ts>>
    +read() Lang or null
    +write(lang Lang) void
  }

  class saved_language {
    <<module, saved-language.ts>>
    +STORAGE_KEY = pos.lang
    +browserStore LangStore
    reads only th or en
  }

  class Language {
    <<type, language.tsx>>
    +lang Lang
    +t(key TextKey) string
    +toggle() void
  }

  class language {
    <<module, language.tsx>>
    +useLanguage() Language
  }

  class text {
    <<module, text.ts>>
    +TEXTS Lang to Texts
    -en English table, defines TextKey
    -th Thai table, type Texts
  }

  class Lang {
    <<type, text.ts>>
    th
    en
  }

  class Texts {
    <<type, text.ts>>
    one string for every TextKey
  }

  class health {
    <<module, health.ts>>
    +TIMEOUT_MS = 5000
    +newTraceparent() header and traceId
    +checkHealth(fetchFn, timeoutMs) Promise~Health~
    -randomHex(bytes) string
    -isAllZero(text) bool
  }

  class Health {
    <<type, health.ts>>
    checking
    up, traceId
    down, traceId
  }

  class Fetch {
    <<type, health.ts>>
    a function like fetch, url and init to Response
  }

  main --> LanguageProvider : wraps
  main --> App : passes fetch
  LanguageProvider --> Language : provides
  LanguageProvider --> LangStore : reads and writes
  saved_language --> LangStore : browserStore is one
  App --> language : useLanguage
  HealthText --> language : useLanguage
  App *-- HealthText
  App --> health : checkHealth
  language --> text : reads TEXTS
  text --> Texts
  text --> Lang
  health --> Health : returns
  health --> Fetch : calls
```

| Item | File | What it does |
| --- | --- | --- |
| `TEXTS`, `Texts`, `TextKey`, `Lang` | `src/i18n/text.ts` | Every text in Thai and English. A key missing from Thai fails `tsc`. |
| type tests | `src/i18n/text.typetest.ts` | Proves that `tsc` refuses a missing key and an unknown key. |
| `LanguageProvider`, `useLanguage`, `Language` | `src/i18n/language.tsx` | The chosen language for every screen. It starts in the saved language, or Thai. |
| `LangStore`, `browserStore`, `STORAGE_KEY` | `src/i18n/saved-language.ts` | Saves the choice on this device in `localStorage`. Reads only `th` or `en`. |
| `checkHealth`, `newTraceparent`, `Health`, `Fetch` | `src/health.ts` | Calls `/healthz` with a fresh `traceparent`, stops after 5 seconds. |
| `App`, `HealthText` | `src/App.tsx` | The shell: top bar, language button, server status with the trace ID. |
| `main` | `src/main.tsx` | Starts the app with the real `fetch`. |

## Server check

```mermaid
sequenceDiagram
  participant App
  participant health as health.ts
  participant Server as Rust server

  App->>health: checkHealth(fetch)
  health->>health: newTraceparent()
  health->>Server: GET /healthz, traceparent 00-id-parent-01
  alt answers within 5 s
    Server-->>health: 200, x-trace-id id
    health-->>App: up, id
  else error, not 200, or 5 s pass
    health-->>App: down, id
  end
  App->>App: shows the status and the ID
```

The ID on the screen is the same ID as in the server log, because the server keeps a valid `traceparent`.
When the server never answers, the screen still shows the ID the app sent. Support can then see that the request never reached the log.
