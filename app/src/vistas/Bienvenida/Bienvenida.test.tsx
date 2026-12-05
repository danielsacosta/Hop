import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { usarIpcFalso } from '../../ipc/falso';
import { Bienvenida } from '.';
import { BienvenidaVista } from './BienvenidaVista';
import type { EstadoBienvenida } from './useBienvenida';

function montar() {
  render(
    <MemoryRouter initialEntries={['/bienvenida']}>
      <Routes>
        <Route path="/bienvenida" element={<Bienvenida />} />
        <Route path="/biblioteca" element={<main aria-label="biblioteca" />} />
      </Routes>
    </MemoryRouter>,
  );
}

const base: EstadoBienvenida = { entorno: 'hecho', steam: 'en_curso', sesion: 'pendiente', porcentajeSteam: 64, error: null };

it('muestra los textos de 5.6 y el progreso de Steam', () => {
  render(<BienvenidaVista estado={base} alEvento={() => {}} />);
  expect(screen.getByRole('heading', { name: /^Tus juegos de Steam,\s*en tu Mac\.$/ })).toBeInTheDocument();
  expect(screen.getByText('Estamos dejando todo listo. Solo toma un momento.')).toBeInTheDocument();
  expect(screen.getByText('Entorno de compatibilidad listo')).toBeInTheDocument();
  expect(screen.getByText('Instalando Steam')).toBeInTheDocument();
  expect(screen.getByText('64%')).toBeInTheDocument();
  expect(screen.getByRole('progressbar', { name: 'Progreso de instalación de Steam' })).toHaveAttribute('aria-valuenow', '64');
  expect(screen.getByText('Inicia sesión en Steam')).toBeInTheDocument();
  expect(screen.getByText('Steam se descarga directamente desde Valve.')).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Logo de Hop' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Comenzar' })).toBeDisabled();
});

it('instala el stack y Steam si faltan, y Comenzar abre el login', async () => {
  let steamInstalado = false;
  const llamadas = usarIpcFalso({
    stack_list: () => ({ stacks: [] }),
    steam_status: () => ({ instalado: steamInstalado, sesion: null, corriendo: false, descargas: [] }),
    steam_install: () => {
      steamInstalado = true;
      return { accion: 'install', detalle: '' };
    },
  });
  montar();
  const comenzar = await screen.findByRole('button', { name: 'Comenzar' });
  await waitFor(() => expect(comenzar).toBeEnabled());
  const cmds = llamadas.map((l) => l.cmd).filter((c) => !c.startsWith('plugin:'));
  expect(cmds.slice(0, 4)).toEqual(['stack_list', 'stack_install', 'steam_status', 'steam_install']);
  expect(llamadas.find((l) => l.cmd === 'stack_install')?.args).toEqual({ stackId: 'wine-11.21-hop2+dxvk-1.10.3' });
  await userEvent.click(comenzar);
  await waitFor(() => expect(llamadas.some((l) => l.cmd === 'steam_login')).toBe(true));
});

it('con sesión iniciada, Comenzar va a la biblioteca', async () => {
  usarIpcFalso();
  montar();
  const comenzar = await screen.findByRole('button', { name: 'Comenzar' });
  await waitFor(() => expect(comenzar).toBeEnabled());
  await userEvent.click(comenzar);
  expect(await screen.findByRole('main', { name: 'biblioteca' })).toBeInTheDocument();
});

it('un error del IPC se muestra', async () => {
  usarIpcFalso({ stack_list: () => { throw new Error('sin red'); } });
  montar();
  expect(await screen.findByRole('alert')).toHaveTextContent('sin red');
});
