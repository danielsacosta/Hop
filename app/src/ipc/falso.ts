// IPC falso para Vitest y Playwright (13.3): mockIPC de Tauri con respuestas por comando.
import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';

export type Respuestas = Record<string, (args: unknown) => unknown>;

export function usarIpcFalso(respuestas: Respuestas): void {
  mockIPC((cmd, args) => {
    const r = respuestas[cmd];
    if (!r) throw new Error(`IPC falso sin respuesta para ${cmd}`);
    return r(args);
  });
}

export { clearMocks };
