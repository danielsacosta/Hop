// 13.3: recorridos completos sobre Vite con mockIPC: V1 → V2 → V3 → V5 → V6 → V2 y V2 → V8 → instalar.
import { expect, test, type Page } from '@playwright/test';

type Llamada = { cmd: string; args: Record<string, unknown> };
type Ventana = { __HOP_IPC__: unknown; __HOP_LLAMADAS__: Llamada[] };

const sinSteam = { instalado: false, sesion: null, corriendo: false, descargas: [] };
const sinSesion = { instalado: true, sesion: null, corriendo: true, descargas: [] };
const conSesion = { instalado: true, sesion: { usuario: 'daniel_acosta', nombre_visible: 'Daniel' }, corriendo: true, descargas: [] };

function corrida(extra: Record<string, unknown>) {
  return {
    run_id: 'run-1',
    exe: 'eldenring.exe',
    args: [],
    stack_id: 'wine-11.21-hop2+dxvk-1.10.3',
    bottle_id: 'steam',
    inicio: 1796040000,
    fin: null,
    estado: 'corriendo',
    pid: 1234,
    exit_code: null,
    log: '',
    wine_log: '',
    muestras: [{ t_s: 1, rss_kb: 2 * 1024 * 1024, cpu: 50 }],
    errores: [],
    capturas: [],
    sonda: null,
    hop_commit: null,
    ...extra,
  };
}

async function conIpc(page: Page, pisar: Record<string, unknown>) {
  await page.addInitScript((p) => {
    (window as unknown as Ventana).__HOP_IPC__ = p;
  }, pisar);
}

const llamadas = (page: Page) => page.evaluate(() => (window as unknown as Ventana).__HOP_LLAMADAS__.map((l) => l.cmd));

test('V1 → V2 → V3 → V5 → V6 → V2', async ({ page }) => {
  await conIpc(page, {
    game_run: corrida({}),
    session_status: { secuencia: [corrida({}), corrida({ estado: 'salio', fin: 1796040004, exit_code: 3 })] },
  });
  // Steam como lo ve V1: sin instalar hasta `steam_install`, sin sesión hasta `steam_login`.
  await page.addInitScript(
    ([sinSteam, sinSesion, conSesion]) => {
      const w = window as unknown as { __HOP_IPC__: Record<string, unknown> };
      let fase = 0;
      w.__HOP_IPC__.steam_status = () => [sinSteam, sinSesion, conSesion][fase];
      w.__HOP_IPC__.steam_install = () => ((fase = Math.max(fase, 1)), { accion: 'install', detalle: '' });
      w.__HOP_IPC__.steam_login = () => ((fase = 2), { accion: 'login', detalle: '' });
    },
    [sinSteam, sinSesion, conSesion],
  );
  await page.goto('/');
  await expect(page).toHaveURL(/\/bienvenida$/);
  const comenzar = page.getByRole('button', { name: 'Comenzar' });
  await expect(comenzar).toBeEnabled();
  await comenzar.click();
  await expect(page).toHaveURL(/\/biblioteca$/);

  await page.getByRole('button', { name: 'Elden Ring' }).click();
  await expect(page).toHaveURL(/\/juego\/1245620$/);
  await page.getByRole('button', { name: 'Jugar', exact: true }).click();

  await expect(page).toHaveURL(/\/jugar\/1245620$/);
  await expect(page.getByText('Jugando ahora')).toBeVisible();

  await expect(page).toHaveURL(/\/error\/1245620\?run=run-1$/);
  await expect(page.getByRole('heading', { name: 'Elden Ring no pudo abrirse' })).toBeVisible();
  await page.getByRole('button', { name: 'Volver a la biblioteca' }).click();
  await expect(page).toHaveURL(/\/biblioteca$/);
  expect(await llamadas(page)).toEqual(expect.arrayContaining(['steam_install', 'steam_login', 'game_run', 'session_status']));
});

test('V2 → V8 → instalar', async ({ page }) => {
  await page.goto('/biblioteca');
  await page.getByRole('button', { name: /instalados/ }).click();
  await expect(page).toHaveURL(/\/no-instalados$/);
  const cuphead = page.locator('div', { hasText: /^Cuphead/ }).last();
  await cuphead.getByRole('button', { name: 'Instalar' }).click();
  await expect.poll(() => llamadas(page)).toContain('library_install');
});
