import { useEffect } from 'react';
import { Route, Routes, useNavigate } from 'react-router';
import { ipc } from './ipc';
import { Biblioteca } from './vistas/Biblioteca';
import { Bienvenida } from './vistas/Bienvenida';
import { NoInstalados } from './vistas/NoInstalados';

/// «/»: sin Steam o sin sesión va al primer arranque (V1); si no, a la biblioteca (V2).
function Arranque() {
  const navegar = useNavigate();
  useEffect(() => {
    ipc
      .steamStatus()
      .then((s) => navegar(s.instalado && s.sesion ? '/biblioteca' : '/bienvenida', { replace: true }))
      .catch(() => navegar('/bienvenida', { replace: true }));
  }, [navegar]);
  return <main aria-label="Hop" />;
}

// 12.5: una ruta por vista de 5.1.
export function Rutas() {
  return (
    <Routes>
      <Route path="/" element={<Arranque />} />
      <Route path="/bienvenida" element={<Bienvenida />} />
      <Route path="/biblioteca" element={<Biblioteca />} />
      <Route path="/no-instalados" element={<NoInstalados />} />
      <Route path="*" element={<main aria-label="Hop" />} />
    </Routes>
  );
}
