import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

// Puerto fijo para Tauri (devUrl) y Playwright.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { target: 'safari17', outDir: 'dist' },
  test: {
    environment: 'jsdom',
    globals: true,
    setupFiles: ['src/pruebas/preparar.ts'],
    include: ['src/**/*.test.{ts,tsx}'],
    css: { modules: { classNameStrategy: 'non-scoped' } },
    reporters: ['default', ['junit', { outputFile: 'test-results/vitest.xml' }]],
  },
});
