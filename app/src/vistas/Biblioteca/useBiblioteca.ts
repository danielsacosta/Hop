// V2 Biblioteca (RF-10 a RF-13, RF-05): filtros, búsqueda, continuar jugando y descargas.
import { useCallback, useEffect, useMemo, useState } from 'react';
import { useNavigate } from 'react-router';
import { ipc, type Juego } from '../../ipc';
import { ahoraUnix } from '../../componentes/formato';
import { es } from '../../textos/es';

export type Chip = (typeof es.biblioteca.chips)[number];

/// «Recientes»: jugados en los últimos 14 días (supuesto: 5.6 no fija el plazo).
const RECIENTE_S = 14 * 86400;

export interface EstadoBiblioteca {
  cargando: boolean;
  error: string | null;
  usuario: string | null;
  continuar: Juego | null;
  juegos: Juego[];
  instalados: number;
  descargas: Juego[];
  chip: Chip;
  busqueda: string;
  ahora: number;
}

export type EventoBiblioteca =
  | { tipo: 'chip'; chip: Chip }
  | { tipo: 'buscar'; texto: string }
  | { tipo: 'abrir'; juego: Juego }
  | { tipo: 'jugarUltimo' }
  | { tipo: 'verNoInstalados' }
  | { tipo: 'perfil' }
  | { tipo: 'abrirSteam' }
  | { tipo: 'pausar' };

export function filtrar(juegos: Juego[], chip: Chip, busqueda: string, ahora: number): Juego[] {
  const q = busqueda.trim().toLowerCase();
  return juegos
    .filter((j) => j.instalado && !j.oculto)
    .filter((j) => !q || j.nombre.toLowerCase().includes(q))
    .filter((j) => {
      switch (chip) {
        case 'Funcionan':
          return j.veredicto === 'funciona_perfecto' || j.veredicto === 'jugable';
        case 'Recientes':
          return j.ultima_vez !== null && ahora - j.ultima_vez <= RECIENTE_S;
        case 'Favoritos':
          return j.favorito;
        case 'No compatibles':
          return j.veredicto === 'no_compatible';
        default:
          return true;
      }
    })
    .sort((a, b) => (chip === 'Recientes' ? (b.ultima_vez ?? 0) - (a.ultima_vez ?? 0) : 0));
}

/// Ruta de un juego: el detalle (V3) o, si no es compatible, la variante de V6 (RF-21).
export function rutaDe(j: Juego): string {
  return j.veredicto === 'no_compatible' ? `/error/${j.appid}?tipo=no_compatible` : `/juego/${j.appid}`;
}

export function useBiblioteca() {
  const navegar = useNavigate();
  const [todos, setTodos] = useState<Juego[]>([]);
  const [usuario, setUsuario] = useState<string | null>(null);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [chip, setChip] = useState<Chip>('Todos');
  const [busqueda, setBusqueda] = useState('');
  const ahora = ahoraUnix();

  useEffect(() => {
    let vivo = true;
    Promise.all([ipc.libraryList(), ipc.steamStatus()])
      .then(([b, s]) => {
        if (!vivo) return;
        setTodos(b.juegos);
        setUsuario(s.sesion?.usuario ?? null);
      })
      .catch((e) => vivo && setError(String(e?.message ?? e)))
      .finally(() => vivo && setCargando(false));
    return () => {
      vivo = false;
    };
  }, []);

  const continuar = useMemo(
    () => todos.filter((j) => j.instalado && j.ultima_vez && j.veredicto !== 'no_compatible').sort((a, b) => (b.ultima_vez ?? 0) - (a.ultima_vez ?? 0))[0] ?? null,
    [todos],
  );

  const estado: EstadoBiblioteca = {
    cargando,
    error,
    usuario,
    continuar,
    juegos: filtrar(todos, chip, busqueda, ahora),
    instalados: todos.filter((j) => j.instalado).length,
    descargas: todos.filter((j) => j.descarga),
    chip,
    busqueda,
    ahora,
  };

  const alEvento = useCallback(
    (ev: EventoBiblioteca) => {
      switch (ev.tipo) {
        case 'chip':
          return setChip(ev.chip);
        case 'buscar':
          return setBusqueda(ev.texto);
        case 'abrir':
          return navegar(rutaDe(ev.juego));
        case 'jugarUltimo':
          return continuar && navegar(`/juego/${continuar.appid}`);
        case 'verNoInstalados':
          return navegar('/no-instalados');
        case 'perfil':
          return navegar('/ajustes');
        case 'abrirSteam':
          // Pedido del usuario: volver a Steam para comprar un juego nuevo.
          return void ipc.steamLogin().catch(() => {});
        case 'pausar':
          // RF-05: Steam pausa desde su página de descargas.
          return void ipc.libraryDownloads().catch(() => {});
      }
    },
    [navegar, continuar],
  );

  return { estado, alEvento };
}
