import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes, useLocation } from 'react-router';
import { AHORA } from '../../ipc/ejemplo';
import { usarIpcFalso } from '../../ipc/falso';
import { Detalle } from '.';

function Ruta() {
  const l = useLocation();
  return <main aria-label={`ruta ${l.pathname}${l.search}`} />;
}

function montar(appid = 1145360) {
  render(
    <MemoryRouter initialEntries={[`/juego/${appid}`]}>
      <Routes>
        <Route path="/juego/:appid" element={<Detalle />} />
        <Route path="*" element={<Ruta />} />
      </Routes>
    </MemoryRouter>,
  );
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(AHORA * 1000);
});
afterEach(() => vi.useRealTimers());

it('muestra el detalle de Hades con los textos de 5.6', async () => {
  usarIpcFalso();
  montar();
  expect(await screen.findByRole('heading', { name: 'Hades' })).toBeInTheDocument();
  expect(screen.getByText('Supergiant Games · Roguelike')).toBeInTheDocument();
  expect(screen.getByText('Tiempo jugado')).toBeInTheDocument();
  expect(screen.getByText('42 h')).toBeInTheDocument();
  expect(screen.getByText('Ayer')).toBeInTheDocument();
  expect(screen.getByText('15 GB')).toBeInTheDocument();
  expect(screen.getByText('Funciona perfecto')).toBeInTheDocument();
  expect(screen.getByText('D3DMetal')).toBeInTheDocument();
  expect(screen.getByText('11')).toBeInTheDocument();
  expect(screen.getByText('Automática')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Volver a la biblioteca' })).toBeInTheDocument();
});

it('favorito, ajustes y jugar', async () => {
  const llamadas = usarIpcFalso();
  montar();
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  const fav = await screen.findByRole('button', { name: 'Añadir a favoritos' });
  await user.click(fav);
  await waitFor(() => expect(fav).toHaveAttribute('aria-pressed', 'true'));
  expect(llamadas.find((l) => l.cmd === 'library_set')?.args).toEqual({ appid: 1145360, marca: 'favorite', valor: true });
  await user.click(screen.getByRole('button', { name: 'Jugar' }));
  expect(screen.getByRole('main', { name: 'ruta /jugar/1145360' })).toBeInTheDocument();
});

it('Jugar en un juego no compatible lleva a V6 sin lanzar (RF-21)', async () => {
  usarIpcFalso();
  montar(2000001);
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  await user.click(await screen.findByRole('button', { name: 'Jugar' }));
  expect(screen.getByRole('main', { name: 'ruta /error/2000001?tipo=no_compatible' })).toBeInTheDocument();
});

it('mientras carga el juego muestra su esqueleto y luego el título', async () => {
  // Pedido del usuario: skeleton mientras carga y aparición suave.
  usarIpcFalso();
  montar();
  expect(document.querySelector('[aria-busy="true"] .esqueleto')).not.toBeNull();
  expect(await screen.findByRole('heading', { name: 'Hades' })).toBeInTheDocument();
  expect(document.querySelector('[aria-busy="true"]')).toBeNull();
});
