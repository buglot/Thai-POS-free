// The page frame around every screen: language of the page, title, font and styles.
// Next.js makes this into `out/index.html` at build time.

import '@fontsource-variable/noto-sans-thai';
import type { Metadata, Viewport } from 'next';
import type { ReactNode } from 'react';
import './style.css';

export const metadata: Metadata = {
  title: 'Thai POS',
};

export const viewport: Viewport = {
  width: 'device-width',
  initialScale: 1,
};

export default function RootLayout(props: { readonly children: ReactNode }) {
  return (
    <html lang="th">
      <body>{props.children}</body>
    </html>
  );
}
