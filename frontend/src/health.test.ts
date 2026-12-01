import { checkHealth, newTraceparent, type Fetch } from './health';

const SERVER_ID = '4bf92f3577b34da6a3ce929d0e0e4736';

/** ok_traceparent_shape: the header follows the rules the server checks in `trace.rs`. */
test('ok_traceparent_shape', () => {
  const trace = newTraceparent();
  expect(trace.header).toMatch(/^00-[0-9a-f]{32}-[0-9a-f]{16}-01$/);
  expect(trace.header.split('-')[1]).toBe(trace.traceId);
  expect(trace.traceId).not.toMatch(/^0+$/);
});

/** ok_traceparent_fresh: two requests never share a trace ID. */
test('ok_traceparent_fresh', () => {
  expect(newTraceparent().traceId).not.toBe(newTraceparent().traceId);
});

/** ok_up_with_server_id: a 200 is `up`, with the ID from `x-trace-id`. */
test('ok_up_with_server_id', async () => {
  let sent: string | null = null;
  const fetchFn: Fetch = async (url, init) => {
    expect(url).toBe('/healthz');
    sent = new Headers(init.headers).get('traceparent');
    return new Response('{"status":"ok"}', { status: 200, headers: { 'x-trace-id': SERVER_ID } });
  };

  const health = await checkHealth(fetchFn);

  expect(health).toEqual({ state: 'up', traceId: SERVER_ID });
  expect(sent).toMatch(/^00-[0-9a-f]{32}-[0-9a-f]{16}-01$/);
});

/** ng_server_error: a 500 is `down`, with the ID the server gave. */
test('ng_server_error', async () => {
  const fetchFn: Fetch = async () => new Response('', { status: 500, headers: { 'x-trace-id': SERVER_ID } });

  expect(await checkHealth(fetchFn)).toEqual({ state: 'down', traceId: SERVER_ID });
});

/** ng_no_network: a network error is `down`, with the ID the app sent. */
test('ng_no_network', async () => {
  let sentId = '';
  const fetchFn: Fetch = async (_url, init) => {
    sentId = new Headers(init.headers).get('traceparent')?.split('-')[1] ?? '';
    throw new TypeError('Failed to fetch');
  };

  const health = await checkHealth(fetchFn);

  expect(health).toEqual({ state: 'down', traceId: sentId });
  expect(sentId).toMatch(/^[0-9a-f]{32}$/);
});

/** ng_timeout: a server that never answers is `down` after the timeout. */
test('ng_timeout', async () => {
  const fetchFn: Fetch = (_url, init) =>
    new Promise((_resolve, reject) => {
      init.signal?.addEventListener('abort', () => reject(new DOMException('aborted', 'AbortError')));
    });

  const health = await checkHealth(fetchFn, 10);

  expect(health.state).toBe('down');
});

/** ng_no_trace_header: an answer without `x-trace-id` keeps the ID the app sent. */
test('ng_no_trace_header', async () => {
  let sentId = '';
  const fetchFn: Fetch = async (_url, init) => {
    sentId = new Headers(init.headers).get('traceparent')?.split('-')[1] ?? '';
    return new Response('{"status":"ok"}', { status: 200 });
  };

  expect(await checkHealth(fetchFn)).toEqual({ state: 'up', traceId: sentId });
});
