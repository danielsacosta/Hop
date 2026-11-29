import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { Rutas } from './rutas';

it('arranca con la región principal de Hop', () => {
  render(
    <MemoryRouter>
      <Rutas />
    </MemoryRouter>,
  );
  expect(screen.getByRole('main', { name: 'Hop' })).toBeInTheDocument();
});
