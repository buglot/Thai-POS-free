// Type tests. `tsc` checks this file. Nothing runs it.
//
// Each `@ts-expect-error` line must fail to compile. If a change to `Texts` lets one of these
// tables compile, the comment has no error to expect, and `tsc` fails.

import type { Texts } from './text';

/** ng_missing_key: a table without `health.down` is refused. */
// @ts-expect-error health.down is missing
export const ngMissingKey: Texts = {
  'app.name': 'Thai POS',
  'lang.switch': 'English',
  'health.title': 'เซิร์ฟเวอร์',
  'health.checking': 'กำลังตรวจเซิร์ฟเวอร์',
  'health.up': 'เซิร์ฟเวอร์ทำงานอยู่',
  'health.traceId': 'รหัสติดตาม',
};

/** ng_unknown_key: a key that English does not have is refused. */
export const ngUnknownKey: Texts = {
  'app.name': 'Thai POS',
  'lang.switch': 'English',
  'health.title': 'เซิร์ฟเวอร์',
  'health.checking': 'กำลังตรวจเซิร์ฟเวอร์',
  'health.up': 'เซิร์ฟเวอร์ทำงานอยู่',
  'health.down': 'เซิร์ฟเวอร์ไม่ตอบสนอง',
  'health.traceId': 'รหัสติดตาม',
  // @ts-expect-error health.typo is not an English key
  'health.typo': 'ผิด',
};
