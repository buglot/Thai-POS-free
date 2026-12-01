// Starts the app in the page's `#root` element with the real `fetch`.

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import { LanguageProvider } from './i18n/language';
import '@fontsource-variable/noto-sans-thai';
import './style.css';

const root = document.getElementById('root');
if (root === null) {
  throw new Error('index.html has no #root element');
}

createRoot(root).render(
  <StrictMode>
    <LanguageProvider>
      <App fetchFn={(url, init) => fetch(url, init)} />
    </LanguageProvider>
  </StrictMode>,
);
