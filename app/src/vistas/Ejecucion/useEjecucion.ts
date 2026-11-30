// V5 Juego en ejecución (RF-20, RF-22): lanza el juego, sigue la corrida y decide adónde volver.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { ipc, type Juego, type Run } from '../../ipc';
import { ahoraUnix } from '../../componentes/formato';

/// Un juego que termina con error antes de este tiempo «se cerró al iniciar» (juegos::CIERRE_AL_INICIAR).
export const CIERRE_AL_INICIAR = 60;
const SONDEO_MS = 1000;

export interface EstadoEjecucion {
  juego: Juego | null;
  corrida: Run | null;
  ahora: number;
  error: string | null;
}

export type EventoEjecucion = { tipo: 'volverAlJuego' } | { tipo: 'forzar' };

export function terminoMal(r: Run): boolean {
  return r.estado === 'salio' && r.exit_code !== null && r.exit_code !== 0 && (r.fin ?? r.inicio) - r.inicio < CIERRE_AL_INICIAR;
}

export function useEjecucion() {
  const { appid } = useParams();
  const id = Number(appid);
  const navegar = useNavigate();
  const [juego, setJuego] = useState<Juego | null>(null);
  const [corrida, setCorrida] = useState<Run | null>(null);
  const [ahora, setAhora] = useState(ahoraUnix());
  const [error, setError] = useState<string | null>(null);
  const lanzado = useRef(false);

  useEffect(() => {
    ipc.libraryList().then((b) => setJuego(b.juegos.find((j) => j.appid === id) ?? null)).catch(() => {});
    if (lanzado.current) return;
    lanzado.current = true;
    ipc
      .gameRun(id)
      .then(setCorrida)
      .catch((e: { code?: string; message?: string }) => {
        if (e?.code === 'no_compatible') navegar(`/error/${id}?tipo=no_compatible`, { replace: true });
        else setError(String(e?.message ?? e));
      });
  }, [id, navegar]);

  useEffect(() => {
    if (!corrida) return;
    const t = setInterval(async () => {
      setAhora(ahoraUnix());
      const r = await ipc.sessionStatus(corrida.run_id).catch(() => null);
      if (!r) return;
      setCorrida(r);
      if (r.estado === 'corriendo') return;
      clearInterval(t);
      navegar(terminoMal(r) ? `/error/${id}?run=${r.run_id}` : `/juego/${id}`, { replace: true });
    }, SONDEO_MS);
    return () => clearInterval(t);
  }, [corrida?.run_id, id, navegar]); // eslint-disable-line react-hooks/exhaustive-deps

  const alEvento = useCallback(
    (ev: EventoEjecucion) => {
      if (!corrida) return;
      if (ev.tipo === 'volverAlJuego') return void ipc.sessionFocus(corrida.run_id);
      return void ipc.sessionKill(corrida.run_id);
    },
    [corrida],
  );

  return { estado: { juego, corrida, ahora, error } satisfies EstadoEjecucion, alEvento };
}
