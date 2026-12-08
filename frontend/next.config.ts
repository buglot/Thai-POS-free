// Next.js builds the app as a static export: HTML, CSS and JavaScript files in `out/`.
// No Node server runs in the shop. The Rust server is the only backend.
//
// During `npm run dev`, `/healthz` goes to the Rust server on port 8080, so the browser
// sees one origin and can read the `x-trace-id` header. A static export cannot rewrite,
// so the rewrite exists only in development.
import type { NextConfig } from 'next';

const RUST_SERVER = 'http://127.0.0.1:8080';

const config: NextConfig = {
  output: 'export',
  reactStrictMode: true,
};

if (process.env.NODE_ENV === 'development') {
  config.output = undefined;
  config.rewrites = async () => [{ source: '/healthz', destination: `${RUST_SERVER}/healthz` }];
}

export default config;
