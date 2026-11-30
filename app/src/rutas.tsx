import { useEffect } from 'react';
import { Route, Routes, useNavigate } from 'react-router';
import { ipc } from './ipc';
import { AjustesApp } from './vistas/AjustesApp';
import { AjustesJuego } from './vistas/AjustesJuego';
import { Biblioteca } from './vistas/Biblioteca';
import { Detalle } from './vistas/Detalle';
import { Ejecucion } from './vistas/Ejecucion';
import { ErrorJuego } from './vistas/Error';
import { Bienvenida } from './vistas/Bienvenida';
import { NoInstalados } from './vistas/NoInstalados';

/// «/»: sin Steam o sin sesión va al primer arranque (V1); si no, a la biblioteca (V2) y, con
/// «Actualizar automáticamente», instala el stack del catálogo si falta.
function Arranque() {
  const navegar = useNavigate();
  useEffect(() => {
    ipc
      .steamStatus()
      .then((s) => {
        const listo = s.instalado && s.sesion;
        navegar(listo ? '/biblioteca' : '/bienvenida', { replace: true });
        // RF-40 «Actualizar automáticamente»: al abrir Hop todavía no hay juego corriendo.
        if (listo) ipc.settingsGet().then((a) => (a.actualizar_auto ? ipc.stackInstall() : null)).catch(() => {});
      })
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
      <Route path="/juego/:appid" element={<Detalle />} />
      <Route path="/juego/:appid/ajustes" element={<AjustesJuego />} />
      <Route path="/jugar/:appid" element={<Ejecucion />} />
      <Route path="/error/:appid" element={<ErrorJuego />} />
      <Route path="/ajustes" element={<AjustesApp />} />
      <Route path="*" element={<main aria-label="Hop" />} />
    </Routes>
  );
}
