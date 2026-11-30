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

test('V2 Biblioteca', async ({ page }) => {
  await page.clock.setFixedTime(new Date(1796040000 * 1000));
  await page.setViewportSize({ width: 1280, height: 1180 });
  await page.goto('/biblioteca');
  await expect(page.getByRole('heading', { name: 'Hades' })).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v2-biblioteca.png');
});

test('V8 No instalados', async ({ page }) => {
  await page.goto('/no-instalados');
  await expect(page.getByText('Cuphead')).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v8-no-instalados.png');
});

test('V3 Detalle del juego', async ({ page }) => {
  await page.clock.setFixedTime(new Date(1796040000 * 1000));
  await page.goto('/juego/1145360');
  await expect(page.getByRole('heading', { name: 'Hades' })).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v3-detalle.png');
});

test('V4 Ajustes del juego', async ({ page }) => {
  await page.goto('/juego/1145360/ajustes');
  await expect(page.getByRole('heading', { name: 'Ajustes · Hades' })).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v4-ajustes-del-juego.png');
});

test('V5 Juego en ejecución', async ({ page }) => {
  await page.clock.setFixedTime(new Date(1796040000 * 1000));
  await page.goto('/jugar/1145360');
  await expect(page.getByText('Sesión de 00:42:13')).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v5-ejecucion.png');
});

test('V6 Error al abrir un juego', async ({ page }) => {
  await page.goto('/error/1245620?run=run-1');
  await expect(page.getByText('Probar con DXVK + MoltenVK')).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v6-error.png');
});

test('V6 No compatible', async ({ page }) => {
  await page.goto('/error/2000001?tipo=no_compatible');
  await expect(page.getByRole('heading', { name: 'Valorant' })).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v6-no-compatible.png');
});

test('V7 Ajustes de la app', async ({ page }) => {
  await page.goto('/ajustes');
  await expect(page.getByText('daniel_acosta')).toBeVisible();
  await expect(page.getByText('~/Library/Hop/Steam')).toBeVisible();
  await lista(page);
  await expect(page).toHaveScreenshot('v7-ajustes-de-la-app.png');
});
