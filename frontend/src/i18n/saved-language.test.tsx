import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { App } from '../App';
import type { Fetch } from '../health';
import { LanguageProvider } from './language';
import { browserStore, STORAGE_KEY, type LangStore } from './saved-language';
import { TEXTS } from './text';

const up: Fetch = async () => new Response('{"status":"ok"}', { status: 200 });

function show(store?: LangStore) {
  return render(
    <LanguageProvider store={store}>
      <App fetchFn={up} />
    </LanguageProvider>,
  );
}

/** ok_first_visit_thai: with nothing saved, the app is in Thai and the page says `lang="th"`. */
test('ok_first_visit_thai', () => {
  show();
  expect(screen.getByText(TEXTS.th['health.title'])).toBeInTheDocument();
  expect(document.documentElement.lang).toBe('th');
});

/** ok_survives_reload: after switching to English, a new page load starts in English. */
test('ok_survives_reload', async () => {
  const first = show();
  await userEvent.click(screen.getByRole('button', { name: TEXTS.th['lang.switch'] }));
  expect(localStorage.getItem(STORAGE_KEY)).toBe('en');
  first.unmount();

  show();

  expect(screen.getByText(TEXTS.en['health.title'])).toBeInTheDocument();
  expect(document.documentElement.lang).toBe('en');
});

/** ok_switch_back_saved: switching back to Thai saves Thai. */
test('ok_switch_back_saved', async () => {
  localStorage.setItem(STORAGE_KEY, 'en');
  show();
  await userEvent.click(screen.getByRole('button', { name: TEXTS.en['lang.switch'] }));
  expect(localStorage.getItem(STORAGE_KEY)).toBe('th');
  expect(document.documentElement.lang).toBe('th');
});

/** ng_bad_saved_value: a saved value that is not `th` or `en` is ignored, and the app is in Thai. */
test('ng_bad_saved_value', () => {
  const bad = ['EN', 'fr', '', '<script>', 'en '];
  for (const value of bad) {
    localStorage.setItem(STORAGE_KEY, value);
    expect(browserStore.read()).toBeNull();
  }
  show();
  expect(screen.getByText(TEXTS.th['health.title'])).toBeInTheDocument();
});

/** ng_storage_refused: when the browser refuses storage, the app starts in Thai and the button still switches. */
test('ng_storage_refused', async () => {
  const getItem = vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
    throw new DOMException('denied', 'SecurityError');
  });
  const setItem = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
    throw new DOMException('denied', 'QuotaExceededError');
  });

  show();
  expect(screen.getByText(TEXTS.th['health.title'])).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: TEXTS.th['lang.switch'] }));
  expect(screen.getByText(TEXTS.en['health.title'])).toBeInTheDocument();

  getItem.mockRestore();
  setItem.mockRestore();
});

/** ok_store_is_used: the provider reads from and writes to the store it is given. */
test('ok_store_is_used', async () => {
  const written: string[] = [];
  const store: LangStore = {
    read: () => 'en',
    write: (lang) => {
      written.push(lang);
    },
  };

  show(store);
  expect(screen.getByText(TEXTS.en['health.title'])).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: TEXTS.en['lang.switch'] }));

  expect(written).toEqual(['th']);
});
