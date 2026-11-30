// V6 Error al abrir un juego (RF-21, RF-23) y su variante «No compatible».
import { useCallback, useEffect, useState } from 'react';
import { useNavigate, useParams, useSearchParams } from 'react-router';
import { ipc, type Juego, type PerfilResuelto } from '../../ipc';

export type Paso = 'motor' | 'verificar' | 'restablecer';

export interface EstadoError {
  juego: Juego | null;
  perfil: PerfilResuelto | null;
  noCompatible: boolean;
  hechos: Paso[];
  avisar: boolean;
  copiado: boolean;
}

export type EventoError =
  | { tipo: 'volver' }
  | { tipo: 'paso'; paso: Paso }
  | { tipo: 'reintentar' }
  | { tipo: 'copiar' }
  | { tipo: 'ocultar' }
  | { tipo: 'avisar' };

export function useError() {
  const { appid } = useParams();
  const id = Number(appid);
  const [params] = useSearchParams();
  const noCompatible = params.get('tipo') === 'no_compatible';
  const runId = params.get('run');
  const navegar = useNavigate();
  const [juego, setJuego] = useState<Juego | null>(null);
  const [perfil, setPerfil] = useState<PerfilResuelto | null>(null);
  const [hechos, setHechos] = useState<Paso[]>([]);
  const [avisar, setAvisar] = useState(false);
  const [copiado, setCopiado] = useState(false);

  useEffect(() => {
    ipc.libraryList().then((b) => {
      const j = b.juegos.find((x) => x.appid === id) ?? null;
      setJuego(j);
      setAvisar(j?.avisar ?? false);
    }).catch(() => {});
    if (!noCompatible) ipc.profileResolve(id).then(setPerfil).catch(() => {});
  }, [id, noCompatible]);

  const hecho = (p: Paso) => setHechos((h) => (h.includes(p) ? h : [...h, p]));

  const alEvento = useCallback(
    async (ev: EventoError) => {
      switch (ev.tipo) {
        case 'volver':
          return navegar(noCompatible ? '/biblioteca' : `/juego/${id}`);
        case 'reintentar':
          return navegar(`/jugar/${id}`);
        case 'paso':
          if (ev.paso === 'motor') {
            if (!perfil?.translator_fallback) return;
            await ipc.profileSet(id, 'translator', perfil.translator_fallback);
            return navegar(`/jugar/${id}`);
          }
          if (ev.paso === 'verificar') await ipc.libraryVerify(id);
          else await ipc.libraryReset(id);
          return hecho(ev.paso);
        case 'copiar': {
          if (!runId) return;
          const r = await ipc.sessionLog(runId);
          await navigator.clipboard?.writeText(r.registro);
          return setCopiado(true);
        }
        case 'ocultar':
          await ipc.librarySet(id, 'hidden', true);
          return navegar('/biblioteca');
        case 'avisar': {
          const m = await ipc.librarySet(id, 'notify', !avisar);
          return setAvisar(m.avisar);
        }
      }
    },
    [id, navegar, noCompatible, perfil, runId, avisar],
  );

  return { estado: { juego, perfil, noCompatible, hechos, avisar, copiado } satisfies EstadoError, alEvento };
}
