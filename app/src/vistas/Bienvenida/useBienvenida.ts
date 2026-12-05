// V1 Primer arranque (RF-01, RF-02): prepara el entorno, instala Steam y espera el login.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { ipc } from '../../ipc';

export type EstadoPaso = 'hecho' | 'en_curso' | 'pendiente';

export interface EstadoBienvenida {
  entorno: EstadoPaso;
  steam: EstadoPaso;
  sesion: EstadoPaso;
  porcentajeSteam: number;
  error: string | null;
}

export type EventoBienvenida = { tipo: 'comenzar' };

/// Stack por defecto (primero del catálogo, 8.3).
export const STACK = 'wine-11.21-hop2+dxvk-1.10.3';
const SONDEO_MS = 3000;

export function useBienvenida() {
  const navegar = useNavigate();
  const [estado, setEstado] = useState<EstadoBienvenida>({ entorno: 'en_curso', steam: 'pendiente', sesion: 'pendiente', porcentajeSteam: 0, error: null });
  const esperandoLogin = useRef(false);

  useEffect(() => {
    let vivo = true;
    let quitar: (() => void) | undefined;
    (async () => {
      try {
        quitar = await ipc.alProgreso((p) => {
          if (p.tarea === 'steam' && p.total) setEstado((e) => ({ ...e, porcentajeSteam: Math.round((p.bytes * 100) / (p.total ?? 1)) }));
        });
        const stacks = await ipc.stackList();
        if (!stacks.stacks.some((s) => s.id === STACK)) await ipc.stackInstall(STACK);
        if (!vivo) return;
        setEstado((e) => ({ ...e, entorno: 'hecho', steam: 'en_curso' }));
        let st = await ipc.steamStatus();
        if (!st.instalado) {
          await ipc.steamInstall();
          st = await ipc.steamStatus();
        }
        if (!vivo) return;
        setEstado((e) => ({ ...e, steam: 'hecho', porcentajeSteam: 100, sesion: st.sesion ? 'hecho' : 'pendiente' }));
      } catch (err) {
        if (vivo) setEstado((e) => ({ ...e, error: String((err as { message?: string })?.message ?? err) }));
      }
    })();
    return () => {
      vivo = false;
      quitar?.();
    };
  }, []);

  // Esperando que el usuario inicie sesión en la ventana de Steam (RF-02).
  useEffect(() => {
    if (estado.sesion !== 'en_curso') return;
    const t = setInterval(async () => {
      const st = await ipc.steamStatus();
      if (st.sesion) {
        setEstado((e) => ({ ...e, sesion: 'hecho' }));
        navegar('/biblioteca');
      }
    }, SONDEO_MS);
    return () => clearInterval(t);
  }, [estado.sesion, navegar]);

  const alEvento = useCallback(
    async (ev: EventoBienvenida) => {
      if (ev.tipo !== 'comenzar') return;
      if (estado.sesion === 'hecho') return navegar('/biblioteca');
      if (estado.steam !== 'hecho' || esperandoLogin.current) return;
      esperandoLogin.current = true;
      await ipc.steamLogin();
      setEstado((e) => ({ ...e, sesion: 'en_curso' }));
    },
    [estado.sesion, estado.steam, navegar],
  );

  return { estado, alEvento };
}
