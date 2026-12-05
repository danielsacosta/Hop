import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { usarIpcFalso } from '../../ipc/falso';
import { AjustesJuego } from '.';

function montar() {
  render(
    <MemoryRouter initialEntries={['/juego/1145360/ajustes']}>
      <Routes>
        <Route path="/juego/:appid/ajustes" element={<AjustesJuego />} />
      </Routes>
    </MemoryRouter>,
  );
}

it('muestra los ajustes con los textos de 5.6', async () => {
  usarIpcFalso({ stack_list: () => ({ stacks: [{ id: 'wine-11.21-hop2+dxvk-1.10.3' }] }) });
  montar();
  expect(await screen.findByRole('heading', { name: 'Ajustes · Hades' })).toBeInTheDocument();
  expect(screen.getByText('Todo viene configurado. Cambia solo si algo falla.')).toBeInTheDocument();
  expect(screen.getByText('Usando el perfil recomendado')).toBeInTheDocument();
  expect(screen.getByText('Traduce DirectX a Metal')).toBeInTheDocument();
  const motor = screen.getByRole('combobox', { name: 'Motor gráfico' });
  expect(motor).toHaveValue('d3dmetal');
  expect(screen.getByRole('option', { name: 'D3DMetal (recomendado)' })).toBeInTheDocument();
  expect(screen.getByRole('option', { name: 'DXVK + MoltenVK' })).toBeInTheDocument();
  expect(screen.getByRole('combobox', { name: 'Versión de Wine' })).toHaveValue('automatica');
  expect(screen.getByRole('option', { name: 'Experimental' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Mostrar FPS' })).toHaveAttribute('aria-pressed', 'true');
  expect(screen.getByRole('button', { name: 'Modo rendimiento' })).toHaveAttribute('aria-pressed', 'false');
  expect(screen.getByRole('button', { name: 'Sincronización vertical' })).toHaveAttribute('aria-pressed', 'true');
  expect(screen.getByText('Prioriza fps sobre batería')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Abrir carpeta del juego' })).toBeInTheDocument();
});

it('cada cambio va a la capa de usuario del perfil', async () => {
  const llamadas = usarIpcFalso({ stack_list: () => ({ stacks: [{ id: 'wine-11.21-hop2+dxvk-1.10.3' }] }) });
  montar();
  await screen.findByRole('heading', { name: 'Ajustes · Hades' });
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Motor gráfico' }), 'dxvk');
  await userEvent.click(screen.getByRole('button', { name: 'Modo rendimiento' }));
  await userEvent.click(screen.getByRole('button', { name: 'Abrir carpeta del juego' }));
  await userEvent.click(screen.getByRole('button', { name: 'Restablecer ajustes' }));
  await waitFor(() => expect(llamadas.some((l) => l.cmd === 'profile_reset')).toBe(true));
  const sets = llamadas.filter((l) => l.cmd === 'profile_set').map((l) => l.args);
  expect(sets).toEqual([
    { appid: 1145360, clave: 'translator', valor: 'dxvk' },
    { appid: 1145360, clave: 'performance_mode', valor: 'true' },
  ]);
  expect(llamadas.some((l) => l.cmd === 'library_open')).toBe(true);
});
