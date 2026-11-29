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
    const w = window as unknown as { __HOP_IPC__?: Record<string, unknown>; __HOP_EMITIR__?: typeof emit };
    // «pendiente»: el comando no responde nunca (para fijar un estado intermedio en una captura).
    const respuesta = (v: unknown) => () => (v === 'pendiente' ? new Promise(() => {}) : v);
    usarIpcFalso(Object.fromEntries(Object.entries(w.__HOP_IPC__ ?? {}).map(([k, v]) => [k, respuesta(v)])));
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
