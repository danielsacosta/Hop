import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { BrowserRouter } from 'react-router';
import './tema/tokens.css';
import { Rutas } from './rutas';

async function iniciar() {
  // Playwright y `vite --mode e2e` usan el IPC falso con los datos del canvas (13.3).
  if (import.meta.env.MODE === 'e2e') {
    const { usarIpcFalso } = await import('./ipc/falso');
    const { emit } = await import('@tauri-apps/api/event');
    const w = window as unknown as { __HOP_IPC__?: Record<string, unknown>; __HOP_EMITIR__?: typeof emit; __HOP_LLAMADAS__?: unknown };
    // «pendiente»: el comando no responde nunca (para fijar un estado intermedio en una captura).
    // `{ secuencia: [...] }`: una respuesta por llamada, y la última se repite (recorridos).
    // Una función (puesta por un addInitScript) responde ella misma.
    const respuesta = (v: unknown) => {
      if (typeof v === 'function') return v as (a: Record<string, unknown>) => unknown;
      const sec = (v as { secuencia?: unknown[] } | null)?.secuencia;
      let i = 0;
      return () => {
        const r = sec ? sec[Math.min(i++, sec.length - 1)] : v;
        return r === 'pendiente' ? new Promise(() => {}) : r;
      };
    };
    w.__HOP_LLAMADAS__ = usarIpcFalso(Object.fromEntries(Object.entries(w.__HOP_IPC__ ?? {}).map(([k, v]) => [k, respuesta(v)])));
    w.__HOP_EMITIR__ = emit;
  }
  const raiz = document.getElementById('raiz');
  if (raiz) {
    createRoot(raiz).render(
      <StrictMode>
        <BrowserRouter>
          <Rutas />
        </BrowserRouter>
      </StrictMode>,
    );
  }
}

void iniciar();
