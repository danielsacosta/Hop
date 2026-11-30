// V7 Ajustes de la app (RF-40 a RF-42).
import { useCallback, useEffect, useState } from 'react';
import { useNavigate } from 'react-router';
import { ipc, type Ajustes, type Almacenamiento, type SteamStatus } from '../../ipc';

export interface EstadoAjustesApp {
  steam: SteamStatus | null;
  ajustes: Ajustes | null;
  almacenamiento: Almacenamiento | null;
  buscando: boolean;
  error: string | null;
}

export type EventoAjustesApp =
  | { tipo: 'volver' }
  | { tipo: 'cerrarSesion' }
  | { tipo: 'buscar' }
  | { tipo: 'cambiarCarpeta' }
  | { tipo: 'ajuste'; clave: 'actualizar_auto' | 'abrir_al_iniciar' | 'idioma'; valor: string };

export function useAjustesApp() {
  const navegar = useNavigate();
  const [steam, setSteam] = useState<SteamStatus | null>(null);
  const [ajustes, setAjustes] = useState<Ajustes | null>(null);
  const [almacenamiento, setAlmacenamiento] = useState<Almacenamiento | null>(null);
  const [buscando, setBuscando] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const fallo = (e: { message?: string }) => setError(String(e?.message ?? e));
    ipc.steamStatus().then(setSteam).catch(fallo);
    ipc.settingsGet().then(setAjustes).catch(fallo);
    ipc.storage().then(setAlmacenamiento).catch(fallo);
  }, []);

  const alEvento = useCallback(
    async (ev: EventoAjustesApp) => {
      try {
        switch (ev.tipo) {
          case 'volver':
            return navegar('/biblioteca');
          case 'cerrarSesion':
            await ipc.steamLogout();
            return navegar('/bienvenida');
          case 'buscar':
            setBuscando(true);
            await ipc.stackInstall();
            setAlmacenamiento(await ipc.storage());
            return;
          case 'cambiarCarpeta': {
            const ruta = await ipc.elegirCarpeta();
            if (!ruta) return;
            await ipc.settingsSet('carpeta_juegos', ruta);
            setAlmacenamiento(await ipc.storage());
            return;
          }
          case 'ajuste':
            return setAjustes(await ipc.settingsSet(ev.clave, ev.valor));
        }
      } catch (e) {
        setError(String((e as { message?: string })?.message ?? e));
      } finally {
        setBuscando(false);
      }
    },
    [navegar],
  );

  return { estado: { steam, ajustes, almacenamiento, buscando, error } satisfies EstadoAjustesApp, alEvento };
}
