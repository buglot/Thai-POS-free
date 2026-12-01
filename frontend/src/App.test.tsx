import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { App } from './App';
import type { Fetch } from './health';
import { LanguageProvider } from './i18n/language';
import { TEXTS, type TextKey } from './i18n/text';

const SERVER_ID = '4bf92f3577b34da6a3ce929d0e0e4736';

const up: Fetch = async () =>
  new Response('{"status":"ok"}', { status: 200, headers: { 'x-trace-id': SERVER_ID } });

const down: Fetch = async () => {
  throw new TypeError('Failed to fetch');
};

function show(fetchFn: Fetch) {
  render(
    <LanguageProvider>
      <App fetchFn={fetchFn} />
    </LanguageProvider>,
  );
}

/** ok_starts_in_thai: the first page is in Thai and checks the server. */
test('ok_starts_in_thai', () => {
  show(up);
  expect(screen.getByText(TEXTS.th['health.checking'])).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'English' })).toBeInTheDocument();
});

/** ok_up_shows_trace_id: a running server shows `up` and the server's trace ID. */
test('ok_up_shows_trace_id', async () => {
  show(up);
  expect(await screen.findByText(TEXTS.th['health.up'])).toBeInTheDocument();
  expect(screen.getByText(SERVER_ID)).toBeInTheDocument();
});

/** ng_down_shows_trace_id: an unreachable server shows `down` and still a trace ID. */
test('ng_down_shows_trace_id', async () => {
  show(down);
  expect(await screen.findByText(TEXTS.th['health.down'])).toBeInTheDocument();
  expect(screen.getByText(/^[0-9a-f]{32}$/)).toBeInTheDocument();
});

/** ok_switch_changes_every_text: after the button, every English text shows, and no Thai letter (U+0E00 to U+0E7F) is left outside the button. */
test('ok_switch_changes_every_text', async () => {
  show(up);
  await screen.findByText(TEXTS.th['health.up']);

  await userEvent.click(screen.getByRole('button', { name: 'English' }));

  const shown: TextKey[] = ['app.name', 'lang.switch', 'health.title', 'health.up'];
  for (const key of shown) {
    expect(screen.getByText(TEXTS.en[key])).toBeInTheDocument();
  }
  expect(screen.getByText(TEXTS.en['health.traceId'])).toBeInTheDocument();
  expect(screen.queryByText(/[\u0E00-\u0E7F]/u, { ignore: 'button' })).toBeNull();
});

/** ok_switch_back: a second tap returns to Thai. */
test('ok_switch_back', async () => {
  show(up);
  await userEvent.click(screen.getByRole('button', { name: 'English' }));
  await userEvent.click(screen.getByRole('button', { name: TEXTS.en['lang.switch'] }));
  expect(screen.getByText(TEXTS.th['health.title'])).toBeInTheDocument();
});

/** ng_outside_provider: a screen drawn without `LanguageProvider` fails loudly instead of showing keys. */
test('ng_outside_provider', () => {
  const quiet = vi.spyOn(console, 'error').mockImplementation(() => {});
  expect(() => render(<App fetchFn={up} />)).toThrow('LanguageProvider');
  quiet.mockRestore();
});

/** ok_badge_matches_state: each status has the badge colour of its state, from the UI kit. */
test('ok_badge_matches_state', async () => {
  show(up);
  expect(screen.getByText(TEXTS.th['health.checking'])).toHaveClass('badge', 'checking');
  expect(await screen.findByText(TEXTS.th['health.up'])).toHaveClass('badge', 'up');
});

/** ng_down_badge_is_red: an unreachable server never shows the green badge. */
test('ng_down_badge_is_red', async () => {
  show(down);
  const badge = await screen.findByText(TEXTS.th['health.down']);
  expect(badge).toHaveClass('badge', 'down');
  expect(badge).not.toHaveClass('up');
});
