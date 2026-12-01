import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { usarIpcFalso } from '../../ipc/falso';
import { NoInstalados } from '.';

it('lista los no instalados e Instalar se lo pide a Steam', async () => {
  const llamadas = usarIpcFalso();
  render(
    <MemoryRouter>
      <NoInstalados />
    </MemoryRouter>,
  );
  expect(await screen.findByText('Cuphead')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'No instalados' })).toBeInTheDocument();
  expect(screen.getByText('Juegos de tu cuenta de Steam que aún no están en esta Mac')).toBeInTheDocument();
  expect(screen.getByText('Al tocar Instalar, Steam descarga el juego y Hop lo agrega solo a tu biblioteca con la configuración recomendada.')).toBeInTheDocument();
  expect(screen.getByText('Anti-cheat: no compatible')).toBeInTheDocument();
  expect(screen.queryByText('Balatro')).not.toBeInTheDocument();
  expect(screen.getAllByRole('button', { name: 'Instalar' })).toHaveLength(7);
  const [primero] = screen.getAllByRole('button', { name: 'Instalar' });
  if (!primero) throw new Error('sin botón Instalar');
  await userEvent.click(primero);
  await waitFor(() => expect(llamadas.find((l) => l.cmd === 'library_install')?.args).toEqual({ appid: 268910 }));
  expect(screen.getAllByRole('button', { name: 'Instalar' })).toHaveLength(6);
});

it('el chip No compatibles deja solo Apex Legends', async () => {
  usarIpcFalso();
  render(
    <MemoryRouter>
      <NoInstalados />
    </MemoryRouter>,
  );
  await screen.findByText('Cuphead');
  await userEvent.click(screen.getByRole('button', { name: 'No compatibles' }));
  expect(screen.queryByText('Cuphead')).not.toBeInTheDocument();
  expect(screen.getByText('Apex Legends')).toBeInTheDocument();
});

it('mientras carga muestra tarjetas esqueleto', () => {
  // Pedido del usuario: skeleton mientras carga.
  usarIpcFalso({ library_list: () => new Promise(() => {}) });
  render(
    <MemoryRouter>
      <NoInstalados />
    </MemoryRouter>,
  );
  expect(document.querySelectorAll('[aria-busy="true"] .esqueleto')).toHaveLength(6);
});
