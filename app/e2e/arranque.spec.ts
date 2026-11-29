import { expect, test } from '@playwright/test';

test('la ventana arranca con el fondo de 5.3', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('main', { name: 'Hop' })).toBeAttached();
  const fondo = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
  expect(fondo).toBe('rgb(10, 10, 11)');
});
