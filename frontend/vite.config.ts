// Vite builds the app. Vitest runs the tests in a fake browser (jsdom).
// During `npm run dev`, `/healthz` goes to the Rust server on port 8080, so the browser
// sees one origin and can read the `x-trace-id` header.
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [react()],
  server: {
    proxy: {
      '/healthz': 'http://127.0.0.1:8080',
    },
  },
  test: {
    environment: 'jsdom',
    globals: true,
    setupFiles: ['src/test-setup.ts'],
  },
});
