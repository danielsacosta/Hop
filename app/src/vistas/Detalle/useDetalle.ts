// V3 Detalle del juego (RF-14, RF-24): métricas, favorito, perfil y «Jugar».
import { useCallback, useEffect, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { ipc, type Juego, type PerfilResuelto } from '../../ipc';
import { ahoraUnix } from '../../componentes/formato';

export interface EstadoDetalle {
  juego: Juego | null;
  perfil: PerfilResuelto | null;
  error: string | null;
  ahora: number;
}

export type EventoDetalle = { tipo: 'volver' } | { tipo: 'favorito' } | { tipo: 'jugar' } | { tipo: 'ajustes' };

export function useDetalle() {
  const { appid } = useParams();
  const id = Number(appid);
  const navegar = useNavigate();
  const [juego, setJuego] = useState<Juego | null>(null);
  const [perfil, setPerfil] = useState<PerfilResuelto | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    Promise.all([ipc.libraryList(), ipc.profileResolve(id)])
      .then(([b, p]) => {
        if (!vivo) return;
        setJuego(b.juegos.find((j) => j.appid === id) ?? null);
        setPerfil(p);
      })
      .catch((e) => vivo && setError(String(e?.message ?? e)));
    return () => {
      vivo = false;
    };
  }, [id]);

  const alEvento = useCallback(
    async (ev: EventoDetalle) => {
      switch (ev.tipo) {
        case 'volver':
          return navegar('/biblioteca');
        case 'ajustes':
          return navegar(`/juego/${id}/ajustes`);
        case 'jugar':
          // RF-21: un juego no compatible no se lanza.
          return navegar(juego?.veredicto === 'no_compatible' ? `/error/${id}?tipo=no_compatible` : `/jugar/${id}`);
        case 'favorito': {
          if (!juego) return;
          const m = await ipc.librarySet(id, 'favorite', !juego.favorito);
          setJuego({ ...juego, favorito: m.favorito });
        }
      }
    },
    [id, juego, navegar],
  );

  return { estado: { juego, perfil, error, ahora: ahoraUnix() } satisfies EstadoDetalle, alEvento };
}
