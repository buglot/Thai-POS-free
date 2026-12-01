// Asks the server whether it runs, with a trace ID that support can search for.
//
// The app makes a W3C `traceparent` for each request, so the ID on the screen is known even
// when the server never answers. When the server answers, the app shows the ID from `x-trace-id`.
// It is the same ID, because the server keeps a valid `traceparent` (see `backend/crates/kernel/src/trace.rs`).
//
// Types in this file:
//
// | Type      | Holds                                              | Why                                              |
// | --------- | -------------------------------------------------- | ------------------------------------------------ |
// | `Health`  | `checking`, `up` with a trace ID, or `down` with a trace ID | The three things the screen can show. `checking` has no ID yet. |
// | `Fetch`   | A function with the shape of `fetch`               | Tests pass a fake server instead of the network. |

export type Health =
  | { readonly state: 'checking' }
  | { readonly state: 'up'; readonly traceId: string }
  | { readonly state: 'down'; readonly traceId: string };

export type Fetch = (url: string, init: RequestInit) => Promise<Response>;

export const TIMEOUT_MS = 5000;

/** 32 random lowercase hex digits for the trace ID and 16 for the parent ID, flags `01`. */
export function newTraceparent(): { header: string; traceId: string } {
  let traceId = randomHex(16);
  while (isAllZero(traceId)) {
    traceId = randomHex(16);
  }
  let parentId = randomHex(8);
  while (isAllZero(parentId)) {
    parentId = randomHex(8);
  }
  return { header: `00-${traceId}-${parentId}-01`, traceId };
}

export async function checkHealth(fetchFn: Fetch, timeoutMs: number = TIMEOUT_MS): Promise<Health> {
  const trace = newTraceparent();
  const abort = new AbortController();
  const timer = setTimeout(() => abort.abort(), timeoutMs);

  let response: Response;
  try {
    response = await fetchFn('/healthz', {
      headers: { traceparent: trace.header },
      signal: abort.signal,
    });
  } catch {
    return { state: 'down', traceId: trace.traceId };
  } finally {
    clearTimeout(timer);
  }

  let traceId = trace.traceId;
  const answered = response.headers.get('x-trace-id');
  if (answered !== null) {
    traceId = answered;
  }

  if (response.ok) {
    return { state: 'up', traceId };
  }
  return { state: 'down', traceId };
}

function randomHex(bytes: number): string {
  const values = crypto.getRandomValues(new Uint8Array(bytes));
  let text = '';
  for (const value of values) {
    text += value.toString(16).padStart(2, '0');
  }
  return text;
}

function isAllZero(text: string): boolean {
  for (const char of text) {
    if (char !== '0') {
      return false;
    }
  }
  return true;
}
