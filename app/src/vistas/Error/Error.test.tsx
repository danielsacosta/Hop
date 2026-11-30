import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes, useLocation } from 'react-router';
import { usarIpcFalso } from '../../ipc/falso';
import { ErrorJuego } from '.';

function Ruta() {
  const l = useLocation();
  return <main aria-label={`ruta ${l.pathname}${l.search}`} />;
}

function montar(url: string) {
  render(
    <MemoryRouter initialEntries={[url]}>
      <Routes>
        <Route path="/error/:appid" element={<ErrorJuego />} />
        <Route path="*" element={<Ruta />} />
      </Routes>
    </MemoryRouter>,
  );
}

it('muestra los tres pasos con los textos de 5.6', async () => {
  usarIpcFalso();
  montar('/error/1245620?run=run-1');
  expect(await screen.findByRole('heading', { name: 'Elden Ring no pudo abrirse' })).toBeInTheDocument();
  expect(screen.getByText('El juego se cerró al iniciar')).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Hop confundido' })).toBeInTheDocument();
  expect(await screen.findByText('Probar con DXVK + MoltenVK')).toBeInTheDocument();
  expect(screen.getByText('Steam repara lo que falte o esté dañado')).toBeInTheDocument();
  expect(screen.getByText('Tus partidas guardadas no se borran')).toBeInTheDocument();
});

it('paso 1 fija el motor de reserva y vuelve a lanzar; pasos 2 y 3 verifican y restablecen', async () => {
  const llamadas = usarIpcFalso();
  montar('/error/1245620?run=run-1');
  const u = userEvent.setup();
  await screen.findByText('Probar con DXVK + MoltenVK');
  await u.click(screen.getByRole('button', { name: 'Verificar: Verificar archivos del juego' }));
  await u.click(screen.getByRole('button', { name: 'Restablecer: Restablecer entorno del juego' }));
  await waitFor(() => expect(llamadas.map((l) => l.cmd)).toEqual(expect.arrayContaining(['library_verify', 'library_reset'])));
  await u.click(screen.getByRole('button', { name: 'Probar: Cambiar motor gráfico' }));
  expect(await screen.findByRole('main', { name: 'ruta /jugar/1245620' })).toBeInTheDocument();
  expect(llamadas.find((l) => l.cmd === 'profile_set')?.args).toMatchObject({ clave: 'translator', valor: 'dxvk' });
});

it('Copiar registro técnico copia el log de la corrida', async () => {
  usarIpcFalso();
  montar('/error/1245620?run=run-1');
  // userEvent.setup instala su propio portapapeles; se pisa después.
  const u = userEvent.setup();
  const escribir = vi.fn().mockResolvedValue(undefined);
  Object.defineProperty(navigator, 'clipboard', { value: { writeText: escribir }, configurable: true });
  await screen.findByRole('heading', { name: 'Elden Ring no pudo abrirse' });
  await u.click(screen.getByRole('button', { name: 'Copiar registro técnico' }));
  await waitFor(() => expect(escribir).toHaveBeenCalledWith('Hop · registro de prueba'));
});

it('el botón de atrás vuelve a la biblioteca (6-error.html)', async () => {
  usarIpcFalso();
  montar('/error/1245620?run=run-1');
  await userEvent.setup().click(await screen.findByRole('button', { name: 'Volver a la biblioteca' }));
  expect(await screen.findByRole('main', { name: 'ruta /biblioteca' })).toBeInTheDocument();
});

it('variante No compatible: ocultar marca hidden y vuelve a la biblioteca; avisar marca notify', async () => {
  const llamadas = usarIpcFalso();
  montar('/error/2000001?tipo=no_compatible');
  const u = userEvent.setup();
  expect(await screen.findByRole('heading', { name: 'Valorant' })).toBeInTheDocument();
  expect(screen.getByText(/anti-cheat que solo funciona en Windows real/)).toBeInTheDocument();
  await u.click(screen.getByRole('button', { name: 'Avisarme si llega a ser compatible' }));
  await waitFor(() => expect(screen.getByRole('button', { name: 'Avisarme si llega a ser compatible' })).toHaveAttribute('aria-pressed', 'true'));
  await u.click(screen.getByRole('button', { name: 'Ocultar de la biblioteca' }));
  expect(await screen.findByRole('main', { name: 'ruta /biblioteca' })).toBeInTheDocument();
  expect(llamadas.filter((l) => l.cmd === 'library_set').map((l) => l.args.marca)).toEqual(['notify', 'hidden']);
});
