// 13.3: una captura por estado visible de cada vista a 1280 × 800 con los datos del canvas.
import { expect, test, type Page } from '@playwright/test';

type Ventana = { __HOP_IPC__: unknown; __HOP_EMITIR__: (e: string, p: unknown) => Promise<void> };

async function conIpc(page: Page, pisar: Record<string, unknown>) {
  await page.addInitScript((p) => {
    (window as unknown as Ventana).__HOP_IPC__ = p;
  }, pisar);
}

async function lista(page: Page) {
  await page.evaluate(() => document.fonts.ready);
}

test('V1 Primer arranque', async ({ page }) => {
  await conIpc(page, { steam_status: { instalado: false, sesion: null, corriendo: false, descargas: [] }, steam_install: 'pendiente' });
  await page.goto('/bienvenida');
  await expect(page.getByText('Instalando Steam')).toBeVisible();
  await page.evaluate(() => (window as unknown as Ventana).__HOP_EMITIR__('progreso', { tarea: 'steam', bytes: 64, total: 100 }));
  await expect(page.getByText('64%')).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v1-primer-arranque.png');
});
