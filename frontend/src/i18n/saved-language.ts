// Keeps the chosen language on this device, so it survives a reload.
//
// The choice lives in the browser's `localStorage` under `pos.lang`, not on the server.
// Each device keeps its own choice, so a kitchen phone can stay in Thai while the cashier uses English.
// Storage holds text anyone on the device can change, so only `th` or `en` is accepted when read.
// A browser in private mode may refuse storage. Then the app still works, in Thai, and forgets the choice.
//
// Types in this file:
//
// | Type        | Holds                                   | Why                                                  |
// | ----------- | --------------------------------------- | ---------------------------------------------------- |
// | `LangStore` | `read()` and `write(lang)`              | `LanguageProvider` uses the browser's store. Tests pass a fake one that refuses. |

import type { Lang } from './text';

export type LangStore = {
  readonly read: () => Lang | null;
  readonly write: (lang: Lang) => void;
};

export const STORAGE_KEY = 'pos.lang';

export const browserStore: LangStore = {
  read() {
    let saved: string | null;
    try {
      saved = localStorage.getItem(STORAGE_KEY);
    } catch {
      return null;
    }
    if (saved === 'th' || saved === 'en') {
      return saved;
    }
    return null;
  },
  write(lang) {
    try {
      localStorage.setItem(STORAGE_KEY, lang);
    } catch {
      // Private mode. The choice lasts until the page closes.
    }
  },
};
