'use client';

// The only page today: the app shell from T-10, with the real `fetch`.
// `'use client'` makes it run in the browser, because it checks the server and switches language there.
// At build time Next.js draws it once in the `checking` state. The browser then runs the check.

import { App } from '../App';
import { LanguageProvider } from '../i18n/language';

export default function Page() {
  return (
    <LanguageProvider>
      <App fetchFn={(url, init) => fetch(url, init)} />
    </LanguageProvider>
  );
}
