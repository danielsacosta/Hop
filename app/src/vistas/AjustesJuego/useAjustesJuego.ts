// V4 Ajustes del juego (RF-30 a RF-32): capa de usuario del perfil, abrir carpeta y restablecer.
import { useCallback, useEffect, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { ipc, type CanalWine, type Juego, type PerfilResuelto, type Traductor } from '../../ipc';

export interface EstadoAjustesJuego {
  juego: Juego | null;
  perfil: PerfilResuelto | null;
  /// Traductores con un stack instalado (P11).
  traductores: Traductor[];
  error: string | null;
}

export type Opcion = 'show_fps' | 'performance_mode' | 'vsync';

export type EventoAjustesJuego =
  | { tipo: 'volver' }
  | { tipo: 'motor'; valor: Traductor }
  | { tipo: 'canal'; valor: CanalWine }
  | { tipo: 'opcion'; clave: Opcion; valor: boolean }
  | { tipo: 'abrirCarpeta' }
  | { tipo: 'restablecer' };

function traductorDe(stack: string): Traductor | null {
  const t = stack.split('+')[1]?.split('-')[0];
  return t === 'dxvk' || t === 'dxmt' || t === 'd3dmetal' ? t : null;
}

export function useAjustesJuego() {
  const { appid } = useParams();
  const id = Number(appid);
  const navegar = useNavigate();
  const [juego, setJuego] = useState<Juego | null>(null);
  const [perfil, setPerfil] = useState<PerfilResuelto | null>(null);
  const [traductores, setTraductores] = useState<Traductor[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    Promise.all([ipc.libraryList(), ipc.profileResolve(id), ipc.stackList()])
      .then(([b, p, s]) => {
        if (!vivo) return;
        setJuego(b.juegos.find((j) => j.appid === id) ?? null);
        setPerfil(p);
        const instalados = s.stacks.map((x) => traductorDe(x.id)).filter((t): t is Traductor => t !== null);
        setTraductores([...new Set([p.translator_recomendado, p.translator, ...instalados])]);
      })
      .catch((e) => vivo && setError(String(e?.message ?? e)));
    return () => {
      vivo = false;
    };
  }, [id]);

  const aplicar = useCallback(
    async (f: () => Promise<PerfilResuelto>) => {
      try {
        setPerfil(await f());
        setError(null);
      } catch (e) {
        setError(String((e as { message?: string })?.message ?? e));
      }
    },
    [],
  );

  const alEvento = useCallback(
    (ev: EventoAjustesJuego) => {
      switch (ev.tipo) {
        case 'volver':
          return navegar(`/juego/${id}`);
        case 'motor':
          return aplicar(() => ipc.profileSet(id, 'translator', ev.valor));
        case 'canal':
          return aplicar(() => ipc.profileSet(id, 'wine_canal', ev.valor));
        case 'opcion':
          return aplicar(() => ipc.profileSet(id, ev.clave, String(ev.valor)));
        case 'restablecer':
          return aplicar(() => ipc.profileReset(id));
        case 'abrirCarpeta':
          return ipc.libraryOpen(id).catch((e) => setError(String(e?.message ?? e)));
      }
    },
    [aplicar, id, navegar],
  );

  return { estado: { juego, perfil, traductores, error } satisfies EstadoAjustesJuego, alEvento };
}
