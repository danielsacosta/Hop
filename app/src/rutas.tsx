import { Route, Routes } from 'react-router';

// 12.5: una ruta por vista de 5.1. Se llenan desde F10.
export function Rutas() {
  return (
    <Routes>
      <Route path="*" element={<main aria-label="Hop" />} />
    </Routes>
  );
}
