// The app shell: a top bar with the language button, and the server status.
//
// Later stories put their screens in `<main>`. The shell checks the server once when it opens.
//
// Types in this file:
//
// | Type     | Holds                                   | Why                                                   |
// | -------- | --------------------------------------- | ----------------------------------------------------- |
// | `Fetch`  | From `health.ts`                        | `main.tsx` passes the real `fetch`. Tests pass a fake server. |
// | `Health` | From `health.ts`                        | What the status box shows.                            |

import { useEffect, useState } from 'react';
import { checkHealth, type Fetch, type Health } from './health';
import { useLanguage } from './i18n/language';

export function App(props: { readonly fetchFn: Fetch }) {
  const { lang, t, toggle } = useLanguage();
  const [health, setHealth] = useState<Health>({ state: 'checking' });

  useEffect(() => {
    let open = true;
    checkHealth(props.fetchFn).then((result) => {
      if (open) {
        setHealth(result);
      }
    });
    return () => {
      open = false;
    };
  }, [props.fetchFn]);

  return (
    <div lang={lang} className="shell">
      <header className="bar">
        <h1>{t('app.name')}</h1>
        <button type="button" onClick={toggle}>
          {t('lang.switch')}
        </button>
      </header>
      <main>
        <section className="health" aria-live="polite">
          <h2>{t('health.title')}</h2>
          <HealthText health={health} />
        </section>
      </main>
    </div>
  );
}

function HealthText(props: { readonly health: Health }) {
  const { t } = useLanguage();
  const health = props.health;

  if (health.state === 'checking') {
    return <p>{t('health.checking')}</p>;
  }

  let status = t('health.down');
  if (health.state === 'up') {
    status = t('health.up');
  }
  return (
    <>
      <p className={health.state}>{status}</p>
      <p>
        {t('health.traceId')}: <code>{health.traceId}</code>
      </p>
    </>
  );
}
