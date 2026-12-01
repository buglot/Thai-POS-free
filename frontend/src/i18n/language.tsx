// The chosen language, shared by every screen.
//
// `LanguageProvider` wraps the app once. A screen calls `useLanguage()` and gets `t(key)`.
// The first visit is Thai. After that, the app starts in the language saved by `saved-language.ts`.
// The page's `lang` attribute follows the choice, so a screen reader reads Thai text as Thai.
//
// Types in this file:
//
// | Type               | Holds                                         | Why                                              |
// | ------------------ | --------------------------------------------- | ------------------------------------------------ |
// | `Language`         | The language, `t(key)`, and `toggle()`        | What a screen needs. It never reads the tables itself. |
// | `LanguageContext`  | The `Language` of the nearest provider, or `null` | `null` means a screen was drawn outside the provider. |

import { createContext, useContext, useEffect, useState, type ReactNode } from 'react';
import { browserStore, type LangStore } from './saved-language';
import { TEXTS, type Lang, type TextKey } from './text';

export type Language = {
  readonly lang: Lang;
  readonly t: (key: TextKey) => string;
  readonly toggle: () => void;
};

const LanguageContext = createContext<Language | null>(null);

export function LanguageProvider(props: { readonly store?: LangStore; readonly children: ReactNode }) {
  const store = props.store ?? browserStore;
  const [lang, setLang] = useState<Lang>(() => store.read() ?? 'th');

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  function t(key: TextKey): string {
    return TEXTS[lang][key];
  }

  function toggle() {
    let next: Lang = 'th';
    if (lang === 'th') {
      next = 'en';
    }
    setLang(next);
    store.write(next);
  }

  return <LanguageContext value={{ lang, t, toggle }}>{props.children}</LanguageContext>;
}

export function useLanguage(): Language {
  const language = useContext(LanguageContext);
  if (language === null) {
    throw new Error('useLanguage() needs a LanguageProvider above it');
  }
  return language;
}
