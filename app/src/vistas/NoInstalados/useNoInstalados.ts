// V8 No instalados (RF-03, RF-04): juegos de la cuenta que no están en la Mac e «Instalar».
import { useCallback, useEffect, useState } from 'react';
import { useNavigate } from 'react-router';
import { ipc, type Juego } from '../../ipc';
import { es } from '../../textos/es';

export type ChipNi = (typeof es.noInstalados.chips)[number];

export interface EstadoNoInstalados {
  juegos: Juego[];
  chip: ChipNi;
  pedidos: number[];
  error: string | null;
  cargando: boolean;
}

export type EventoNoInstalados = { tipo: 'chip'; chip: ChipNi } | { tipo: 'instalar'; appid: number } | { tipo: 'volver' };

export function filtrarNi(juegos: Juego[], chip: ChipNi): Juego[] {
  return juegos
    .filter((j) => !j.instalado && !j.descarga && !j.oculto)
    .filter((j) => (chip === 'Compatibles' ? j.veredicto !== null && j.veredicto !== 'no_compatible' : chip === 'No compatibles' ? j.veredicto === 'no_compatible' : true));
}

export function useNoInstalados() {
  const navegar = useNavigate();
  const [todos, setTodos] = useState<Juego[]>([]);
  const [chip, setChip] = useState<ChipNi>('Todos');
  const [pedidos, setPedidos] = useState<number[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [cargando, setCargando] = useState(true);

  useEffect(() => {
    ipc
      .libraryList()
      .then((b) => setTodos(b.juegos))
      .catch((e) => setError(String(e?.message ?? e)))
      .finally(() => setCargando(false));
  }, []);

  const alEvento = useCallback(
    async (ev: EventoNoInstalados) => {
      if (ev.tipo === 'chip') return setChip(ev.chip);
      if (ev.tipo === 'volver') return navegar('/biblioteca');
      try {
        await ipc.libraryInstall(ev.appid);
        setPedidos((p) => [...p, ev.appid]);
      } catch (e) {
        setError(String((e as { message?: string })?.message ?? e));
      }
    },
    [navegar],
  );

  return { estado: { juegos: filtrarNi(todos, chip), chip, pedidos, error, cargando } satisfies EstadoNoInstalados, alEvento };
}
