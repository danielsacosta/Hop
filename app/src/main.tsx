import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { BrowserRouter } from 'react-router';
import './tema/tokens.css';
import { Rutas } from './rutas';

const raiz = document.getElementById('raiz');
if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <BrowserRouter>
        <Rutas />
      </BrowserRouter>
    </StrictMode>,
  );
}
