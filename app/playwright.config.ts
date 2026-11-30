import { defineConfig } from '@playwright/test';

// 13.3: recorridos y capturas de la interfaz completa sobre Vite con mockIPC, a 1280 × 800.
export default defineConfig({
  testDir: 'e2e',
  fullyParallel: true,
  reporter: [['list'], ['junit', { outputFile: 'test-results/e2e.xml' }]],
  // Puerto propio y sin reutilizar: un `tauri dev` en el 1420 no se mezcla con las pruebas.
  use: { baseURL: 'http://localhost:1430', viewport: { width: 1280, height: 800 }, locale: 'es-CO' },
  expect: { toHaveScreenshot: { maxDiffPixelRatio: 0.01 } },
  webServer: { command: 'npx vite --mode e2e --port 1430 --strictPort', url: 'http://localhost:1430', reuseExistingServer: false },
  projects: [{ name: 'chromium', use: { browserName: 'chromium' } }],
});
