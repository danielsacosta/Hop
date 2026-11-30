import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes, useLocation } from 'react-router';
import { usarIpcFalso } from '../../ipc/falso';
import { AjustesApp } from '.';
import { iniciales } from './AjustesAppVista';

function Ruta() {
  const l = useLocation();
  return <main aria-label={`ruta ${l.pathname}`} />;
}

function montar() {
  render(
    <MemoryRouter initialEntries={['/ajustes']}>
      <Routes>
        <Route path="/ajustes" element={<AjustesApp />} />
        <Route path="*" element={<Ruta />} />
      </Routes>
    </MemoryRouter>,
  );
}

it('muestra cuenta, compatibilidad, almacenamiento y general con los textos de 5.6', async () => {
  usarIpcFalso();
  montar();
  expect(screen.getByRole('heading', { name: 'Ajustes' })).toBeInTheDocument();
  expect(await screen.findByText('daniel_acosta')).toBeInTheDocument();
  expect(screen.getByText('DA')).toBeInTheDocument();
  expect(screen.getByText('Conectado')).toBeInTheDocument();
  expect(screen.getByText('Wine y traductores gráficos al día')).toBeInTheDocument();
  expect(screen.getByText('Solo cuando no estés jugando')).toBeInTheDocument();
  expect(await screen.findByText('~/Library/Hop/Steam')).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Uso del disco' })).toBeInTheDocument();
  expect(screen.getByRole('option', { name: 'English' })).toBeDisabled();
  expect(await screen.findByRole('button', { name: 'Actualizar automáticamente' })).toHaveAttribute('aria-pressed', 'true');
  expect(screen.getByRole('button', { name: 'Abrir Hop al iniciar la Mac' })).toHaveAttribute('aria-pressed', 'false');
});

it('los interruptores guardan el ajuste y Buscar actualizaciones instala el stack del catálogo', async () => {
  const llamadas = usarIpcFalso();
  montar();
  const u = userEvent.setup();
  await screen.findByText('daniel_acosta');
  await u.click(await screen.findByRole('button', { name: 'Abrir Hop al iniciar la Mac' }));
  await waitFor(() => expect(screen.getByRole('button', { name: 'Abrir Hop al iniciar la Mac' })).toHaveAttribute('aria-pressed', 'true'));
  expect(llamadas.find((l) => l.cmd === 'settings_set')?.args).toEqual({ clave: 'abrir_al_iniciar', valor: 'true' });
  await u.click(screen.getByRole('button', { name: 'Buscar actualizaciones' }));
  await waitFor(() => expect(llamadas.find((l) => l.cmd === 'stack_install')?.args).toEqual({}));
});

it('Cerrar sesión cierra Steam y vuelve al primer arranque', async () => {
  const llamadas = usarIpcFalso();
  montar();
  const u = userEvent.setup();
  await screen.findByText('daniel_acosta');
  await u.click(screen.getByRole('button', { name: 'Cerrar sesión' }));
  expect(await screen.findByRole('main', { name: 'ruta /bienvenida' })).toBeInTheDocument();
  expect(llamadas.some((l) => l.cmd === 'steam_logout')).toBe(true);
});

it('iniciales del usuario', () => {
  expect(iniciales('daniel_acosta')).toBe('DA');
  expect(iniciales('gaben')).toBe('G');
});

it('RF-41: Cambiar abre el selector y guarda la carpeta elegida', async () => {
  const llamadas = usarIpcFalso();
  montar();
  await screen.findByText('daniel_acosta');
  await userEvent.setup().click(screen.getByRole('button', { name: 'Cambiar' }));
  await waitFor(() => expect(llamadas.find((l) => l.cmd === 'settings_set')?.args).toEqual({ clave: 'carpeta_juegos', valor: '/Volumes/Juegos' }));
  expect(llamadas.map((l) => l.cmd)).toContain('plugin:dialog|open');
});

it('RF-41: si se cancela el selector no cambia nada', async () => {
  const llamadas = usarIpcFalso({ 'plugin:dialog|open': () => null });
  montar();
  await screen.findByText('daniel_acosta');
  await userEvent.setup().click(screen.getByRole('button', { name: 'Cambiar' }));
  await waitFor(() => expect(llamadas.map((l) => l.cmd)).toContain('plugin:dialog|open'));
  expect(llamadas.some((l) => l.cmd === 'settings_set')).toBe(false);
});
