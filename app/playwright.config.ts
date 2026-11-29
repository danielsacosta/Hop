import { defineConfig } from '@playwright/test';

// 13.3: recorridos y capturas de la interfaz completa sobre Vite con mockIPC, a 1280 × 800.
export default defineConfig({
  testDir: 'e2e',
  fullyParallel: true,
  reporter: [['list'], ['junit', { outputFile: 'test-results/e2e.xml' }]],
  use: { baseURL: 'http://localhost:1420', viewport: { width: 1280, height: 800 }, locale: 'es-CO' },
  expect: { toHaveScreenshot: { maxDiffPixelRatio: 0.01 } },
  webServer: { command: 'npx vite --mode e2e', url: 'http://localhost:1420', reuseExistingServer: true },
  projects: [{ name: 'chromium', use: { browserName: 'chromium' } }],
});
