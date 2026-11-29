import { expect, test } from '@playwright/test';

test('con sesión de Steam, el arranque lleva a la biblioteca', async ({ page }) => {
  await page.goto('/');
  await expect(page).toHaveURL(/\/biblioteca$/);
  const fondo = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
  expect(fondo).toBe('rgb(10, 10, 11)');
});

test('sin Steam, el arranque lleva al primer arranque', async ({ page }) => {
  await page.addInitScript(() => {
    (window as unknown as { __HOP_IPC__: unknown }).__HOP_IPC__ = { steam_status: { instalado: false, sesion: null, corriendo: false, descargas: [] }, steam_install: 'pendiente' };
  });
  await page.goto('/');
  await expect(page).toHaveURL(/\/bienvenida$/);
  await expect(page.getByText('Instalando Steam')).toBeVisible();
});
