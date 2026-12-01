// Every text the app shows, in Thai and in English.
//
// English is written first. Its keys define `TextKey`. The Thai table has the type `Texts`,
// so a key missing from Thai, or a key that English does not have, fails `tsc`.
// A screen never holds a text of its own. It calls `t(key)` from `language.tsx`.
//
// Types in this file:
//
// | Type      | Holds                                   | Why                                                        |
// | --------- | --------------------------------------- | ---------------------------------------------------------- |
// | `Lang`    | `'th'` or `'en'`                        | The two languages of phase 1. Thai first, as the shop's language. |
// | `TextKey` | A key of the English table, such as `'health.down'` | A misspelt key fails `tsc` where it is used.   |
// | `Texts`   | One string for every `TextKey`          | The type of each language's table.                         |

const en = {
  'app.name': 'Thai POS',
  'lang.switch': 'ภาษาไทย',
  'health.title': 'Server',
  'health.checking': 'Checking the server',
  'health.up': 'The server is running',
  'health.down': 'The server is not answering',
  'health.traceId': 'Trace ID',
} as const;

export type Lang = 'th' | 'en';
export type TextKey = keyof typeof en;
export type Texts = { readonly [K in TextKey]: string };

const th: Texts = {
  'app.name': 'Thai POS',
  'lang.switch': 'English',
  'health.title': 'เซิร์ฟเวอร์',
  'health.checking': 'กำลังตรวจเซิร์ฟเวอร์',
  'health.up': 'เซิร์ฟเวอร์ทำงานอยู่',
  'health.down': 'เซิร์ฟเวอร์ไม่ตอบสนอง',
  'health.traceId': 'รหัสติดตาม (Trace ID)',
};

export const TEXTS: { readonly [L in Lang]: Texts } = { th, en };
