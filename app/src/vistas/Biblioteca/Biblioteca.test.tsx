import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes, useLocation } from 'react-router';
import { AHORA, biblioteca } from '../../ipc/ejemplo';
import { usarIpcFalso } from '../../ipc/falso';
import { Biblioteca } from '.';
import { iniciales } from './BibliotecaVista';
import { filtrar } from './useBiblioteca';

function Ruta() {
  const l = useLocation();
  return <main aria-label={`ruta ${l.pathname}${l.search}`} />;
}

function montar() {
  render(
    <MemoryRouter initialEntries={['/biblioteca']}>
      <Routes>
        <Route path="/biblioteca" element={<Biblioteca />} />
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

it('muestra la biblioteca con los textos de 5.6', async () => {
  usarIpcFalso();
  montar();
  expect(await screen.findByRole('heading', { name: 'Hades' })).toBeInTheDocument();
  expect(screen.getByText('Continuar jugando')).toBeInTheDocument();
  expect(screen.getByText('42 h jugadas · Última vez ayer')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Perfil de Steam: daniel_acosta' })).toHaveTextContent('DA');
  expect(screen.getByRole('searchbox', { name: 'Buscar juego' })).toHaveAttribute('placeholder', 'Buscar en tu biblioteca');
  expect(screen.getByText('8 instalados · Ver no instalados')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Valorant' })).toHaveTextContent('Anti-cheat: no compatible');
  expect(screen.getByRole('progressbar', { name: 'Progreso de Balatro' })).toHaveAttribute('aria-valuenow', '72');
  expect(screen.getByRole('button', { name: 'Pausar Balatro' })).toBeInTheDocument();
  const nav = screen.getByRole('navigation', { name: 'Principal' });
  expect(within(nav).getByRole('link', { name: 'Biblioteca' })).toHaveAttribute('aria-current', 'page');
  expect(within(nav).getByRole('button', { name: 'Jugar último juego' })).toBeInTheDocument();
  expect(within(nav).getByRole('link', { name: 'Ajustes de la app' })).toBeInTheDocument();
});

it('los chips filtran y la búsqueda también', async () => {
  usarIpcFalso();
  montar();
  await screen.findByRole('heading', { name: 'Hades' });
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  await user.click(screen.getByRole('button', { name: 'Favoritos' }));
  expect(screen.getByRole('button', { name: 'Favoritos' })).toHaveAttribute('aria-pressed', 'true');
  expect(screen.getByRole('button', { name: 'Hollow Knight' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Celeste' })).not.toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Todos' }));
  await user.type(screen.getByRole('searchbox'), 'cel');
  expect(screen.getByRole('button', { name: 'Celeste' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Hollow Knight' })).not.toBeInTheDocument();
});

it('un juego lleva al detalle y uno no compatible a V6', async () => {
  usarIpcFalso();
  montar();
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  await user.click(await screen.findByRole('button', { name: 'Valorant' }));
  expect(screen.getByRole('main', { name: 'ruta /error/2000001?tipo=no_compatible' })).toBeInTheDocument();
});

it('Jugar del continuar jugando lleva al detalle de Hades', async () => {
  usarIpcFalso();
  montar();
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  await user.click(await screen.findByRole('button', { name: 'Jugar' }));
  expect(screen.getByRole('main', { name: 'ruta /juego/1145360' })).toBeInTheDocument();
});

it('Funcionan, Recientes y No compatibles', () => {
  const nombres = (chip: Parameters<typeof filtrar>[1]) => filtrar(biblioteca.juegos, chip, '', AHORA).map((j) => j.nombre);
  expect(nombres('Funcionan')).not.toContain('Valorant');
  expect(nombres('No compatibles')).toEqual(['Valorant']);
  expect(nombres('Recientes')[0]).toBe('Hades');
  expect(nombres('Todos')).not.toContain('Balatro');
  expect(iniciales('daniel_acosta')).toBe('DA');
});

it('RF-05: la pausa de una descarga abre las descargas de Steam', async () => {
  vi.useRealTimers();
  const llamadas = usarIpcFalso();
  montar();
  await userEvent.setup().click(await screen.findByRole('button', { name: 'Pausar Balatro' }));
  expect(llamadas.some((l) => l.cmd === 'library_downloads')).toBe(true);
});

it('sin juegos instalados avisa que están en No instalados', async () => {
  // Pedido del usuario: que se entienda dónde están los juegos de Steam.
  usarIpcFalso({ library_list: () => ({ juegos: biblioteca.juegos.map((j) => ({ ...j, instalado: false })) }) });
  montar();
  const aviso = await screen.findByRole('region', { name: 'Aún no tienes juegos instalados en esta Mac' });
  expect(aviso).toHaveTextContent('Tus juegos de Steam están en No instalados');
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  await user.click(within(aviso).getByRole('button', { name: 'Ver no instalados' }));
  expect(screen.getByRole('main', { name: 'ruta /no-instalados' })).toBeInTheDocument();
});

it('con juegos instalados no hay aviso', async () => {
  usarIpcFalso();
  montar();
  await screen.findByRole('heading', { name: 'Hades' });
  expect(screen.queryByRole('region', { name: 'Aún no tienes juegos instalados en esta Mac' })).not.toBeInTheDocument();
});

it('Abrir Steam abre la ventana de Steam', async () => {
  // Pedido del usuario: volver a Steam para comprar un juego nuevo.
  const llamadas = usarIpcFalso();
  montar();
  await screen.findByRole('heading', { name: 'Hades' });
  const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  await user.click(screen.getByRole('button', { name: 'Abrir Steam' }));
  expect(llamadas.some((l) => l.cmd === 'steam_login')).toBe(true);
});

it('mientras carga muestra tarjetas esqueleto y no el aviso de vacía', async () => {
  // Pedido del usuario: skeleton mientras carga.
  usarIpcFalso({ library_list: () => new Promise(() => {}) });
  montar();
  const rejilla = await screen.findByText('Tus juegos').then(() => document.querySelector('[aria-busy="true"]'));
  expect(rejilla).not.toBeNull();
  expect(rejilla?.querySelectorAll('.esqueleto')).toHaveLength(8);
  expect(screen.queryByRole('region', { name: 'Aún no tienes juegos instalados en esta Mac' })).not.toBeInTheDocument();
});
