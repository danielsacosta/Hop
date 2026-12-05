// IPC falso para Vitest, Playwright y `vite --mode e2e` (13.3): mockIPC de Tauri con los datos
// de ejemplo del canvas. Cada prueba puede pisar las respuestas que necesite.
import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import * as ej from './ejemplo';

export type Respuestas = Record<string, (args: Record<string, unknown>) => unknown>;

/// Respuestas de ejemplo para cada comando de hop_model::ipc::COMANDOS.
export function respuestasDeEjemplo(): Respuestas {
  const accion = (accion: string) => () => ({ accion, detalle: '' });
  return {
    stack_list: () => ({ stacks: [{ id: 'wine-11.21-hop2+dxvk-1.10.3' }] }),
    stack_install: () => ({ stack: { id: 'wine-11.21-hop2+dxvk-1.10.3' }, ya_estaba: true }),
    steam_status: () => ej.steam,
    steam_install: accion('install'),
    steam_login: accion('login'),
    steam_logout: accion('logout'),
    library_list: () => ej.biblioteca,
    library_install: accion('install'),
    library_verify: accion('verify'),
    library_set: (a) => ({ appid: a.appid, favorito: a.marca === 'favorite' && a.valor, oculto: a.marca === 'hidden' && a.valor, avisar: a.marca === 'notify' && a.valor }),
    library_open: accion('open'),
    profile_resolve: (a) => ej.perfil(a.appid as number),
    profile_set: (a) => ({ ...ej.perfil(a.appid as number), personalizado: true }),
    profile_reset: (a) => ej.perfil(a.appid as number),
    game_run: () => ej.corrida('run-1796037467-1'),
    session_status: (a) => ej.corrida(a.runId as string),
    session_focus: (a) => ej.corrida(a.runId as string),
    session_log: (a) => ({ run_id: a.runId, registro: 'Hop · registro de prueba' }),
    library_reset: () => [],
    library_downloads: accion('steam://open/downloads'),
    session_kill: (a) => ({ ...ej.corrida(a.runId as string), estado: 'forzado' }),
    bottle_reset: () => ({ bottle_id: 'game-1', version: 2 }),
    settings_get: () => ej.ajustes,
    settings_set: (a) => ({ ...ej.ajustes, [a.clave as string]: a.valor === 'true' }),
    storage: () => ej.almacenamiento,
    'plugin:dialog|open': () => '/Volumes/Juegos',
  };
}

/// Instala el IPC falso; `pisar` reemplaza respuestas puntuales. Devuelve las llamadas recibidas.
export function usarIpcFalso(pisar: Respuestas = {}): { cmd: string; args: Record<string, unknown> }[] {
  const llamadas: { cmd: string; args: Record<string, unknown> }[] = [];
  const r = { ...respuestasDeEjemplo(), ...pisar };
  mockIPC(
    (cmd, args) => {
      const a = (args ?? {}) as Record<string, unknown>;
      llamadas.push({ cmd, args: a });
      const f = r[cmd];
      if (!f) throw new Error(`IPC falso sin respuesta para ${cmd}`);
      return f(a);
    },
    { shouldMockEvents: true },
  );
  return llamadas;
}

export { clearMocks };
