import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes, useLocation } from 'react-router';
import { AHORA, corrida } from '../../ipc/ejemplo';
import { usarIpcFalso } from '../../ipc/falso';
import { Ejecucion } from '.';
import { terminoMal } from './useEjecucion';

function Ruta() {
  const l = useLocation();
  return <main aria-label={`ruta ${l.pathname}${l.search}`} />;
}

function montar() {
  render(
    <MemoryRouter initialEntries={['/jugar/1145360']}>
      <Routes>
        <Route path="/jugar/:appid" element={<Ejecucion />} />
        <Route path="*" element={<Ruta />} />
      </Routes>
    </MemoryRouter>,
  );
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'] });
  vi.setSystemTime(AHORA * 1000);
});
afterEach(() => vi.useRealTimers());

it('muestra la sesión con los textos de 5.6 y FPS, CPU y memoria de la última muestra (P4)', async () => {
  usarIpcFalso();
  montar();
  expect(await screen.findByRole('heading', { name: 'Hades' })).toBeInTheDocument();
  expect(screen.getByText('Jugando ahora')).toBeInTheDocument();
  expect(screen.getByText('Sesión de 00:42:13')).toBeInTheDocument();
  expect(screen.getByText('60')).toBeInTheDocument();
  expect(screen.getByText('38%')).toBeInTheDocument();
  expect(screen.getByText('3,1 GB')).toBeInTheDocument();
});

it('Volver al juego y Forzar cierre llaman a session_focus y session_kill', async () => {
  vi.useRealTimers();
  const llamadas = usarIpcFalso();
  montar();
  const u = userEvent.setup();
  await screen.findByRole('heading', { name: 'Hades' });
  await u.click(screen.getByRole('button', { name: 'Volver al juego' }));
  await u.click(screen.getByRole('button', { name: 'Forzar cierre' }));
  expect(llamadas.map((l) => l.cmd)).toEqual(expect.arrayContaining(['game_run', 'session_focus', 'session_kill']));
});

it('al cerrarse al iniciar va a V6 con la corrida; al terminar bien vuelve al detalle', async () => {
  const fin = (exit: number) => () => ({ ...corrida('run-1'), estado: 'salio', inicio: AHORA - 5, fin: AHORA, exit_code: exit });
  usarIpcFalso({ game_run: () => corrida('run-1'), session_status: fin(3) });
  montar();
  await screen.findByRole('heading', { name: 'Hades' });
  await act(() => vi.advanceTimersByTimeAsync(1100));
  expect(await screen.findByRole('main', { name: 'ruta /error/1145360?run=run-1' })).toBeInTheDocument();
});

it('un error no_compatible al lanzar lleva a la variante', async () => {
  usarIpcFalso({
    game_run: () => {
      throw { code: 'no_compatible', message: 'no compatible' };
    },
  });
  montar();
  expect(await screen.findByRole('main', { name: 'ruta /error/1145360?tipo=no_compatible' })).toBeInTheDocument();
});

it('sin reporte de FPS (otro traductor) muestra «—»', async () => {
  const sinFps = () => ({ ...corrida('run-1'), muestras: [{ t_s: 1, rss_kb: 1024, cpu: 5, fps: null }] });
  usarIpcFalso({ game_run: sinFps, session_status: sinFps });
  montar();
  await screen.findByRole('heading', { name: 'Hades' });
  expect(screen.getByText('—')).toBeInTheDocument();
});

it('terminoMal: solo salida con error antes de 60 s', () => {
  const r = { ...corrida('r'), estado: 'salio' as const, inicio: 0, fin: 30, exit_code: 1 };
  expect(terminoMal(r)).toBe(true);
  expect(terminoMal({ ...r, exit_code: 0 })).toBe(false);
  expect(terminoMal({ ...r, fin: 61 })).toBe(false);
  expect(terminoMal({ ...r, estado: 'forzado' })).toBe(false);
});
