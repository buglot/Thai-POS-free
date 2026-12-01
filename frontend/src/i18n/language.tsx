// The chosen language, shared by every screen.
//
// `LanguageProvider` wraps the app once. A screen calls `useLanguage()` and gets `t(key)`.
// The app starts in Thai. Saving the choice across a reload is US-003.
//
// Types in this file:
//
// | Type               | Holds                                         | Why                                              |
// | ------------------ | --------------------------------------------- | ------------------------------------------------ |
// | `Language`         | The language, `t(key)`, and `toggle()`        | What a screen needs. It never reads the tables itself. |
// | `LanguageContext`  | The `Language` of the nearest provider, or `null` | `null` means a screen was drawn outside the provider. |

import { createContext, useContext, useState, type ReactNode } from 'react';
import { TEXTS, type Lang, type TextKey } from './text';

export type Language = {
  readonly lang: Lang;
  readonly t: (key: TextKey) => string;
  readonly toggle: () => void;
};

const LanguageContext = createContext<Language | null>(null);

export function LanguageProvider(props: { readonly start?: Lang; readonly children: ReactNode }) {
  const [lang, setLang] = useState<Lang>(props.start ?? 'th');

  function t(key: TextKey): string {
    return TEXTS[lang][key];
  }

  function toggle() {
    if (lang === 'th') {
      setLang('en');
    } else {
      setLang('th');
    }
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
