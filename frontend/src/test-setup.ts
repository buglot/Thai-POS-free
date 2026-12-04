import '@testing-library/jest-dom/vitest';

// Each test starts as a first visit.
afterEach(() => {
  localStorage.clear();
});
