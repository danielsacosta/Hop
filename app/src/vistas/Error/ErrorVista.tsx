import { AlCargar, BotonIcono, BotonPrimario, BotonSecundario, Cristal, Iconos, Mancha } from '../../componentes';
import { es } from '../../textos/es';
import c from './Error.module.css';
import type { EstadoError, EventoError, Paso } from './useError';

const t = es.error;

/// «Hop confundido» (6-error.html): el logo con los ojos entrecerrados.
function Confundido() {
  return (
    <svg role="img" aria-label="Hop confundido" className={c.mascota} width="72" height="72" viewBox="0 0 120 120">
      <path d="M60 36V24c0-8 6-12 12-12s10 5 8 11" fill="none" stroke="#F2F2F2" strokeWidth="5" strokeLinecap="round" />
      <path d="M30 36H90a26 26 0 0 1 25 33l-6 22a14 14 0 0 1-25 4l-6-9H42l-6 9a14 14 0 0 1-25-4L5 69A26 26 0 0 1 30 36z" fill="#F2F2F2" />
      <g fill="#0A0A0B" opacity="0.5">
        <rect x="23" y="56" width="14" height="4.5" rx="2.25" />
        <rect x="27.75" y="51.25" width="4.5" height="14" rx="2.25" />
        <circle cx="90" cy="53" r="3" />
        <circle cx="90" cy="64" r="3" />
        <circle cx="84.5" cy="58.5" r="3" />
        <circle cx="95.5" cy="58.5" r="3" />
      </g>
      <rect x="49" y="56" width="9" height="3.5" rx="1.75" fill="#0A0A0B" />
      <rect x="62" y="56" width="9" height="3.5" rx="1.75" fill="#0A0A0B" />
    </svg>
  );
}

function Fondo() {
  return (
    <>
      <Mancha estilo={{ top: -140, left: '18%', width: 520, height: 520, background: '#444448', filter: 'blur(150px)', opacity: 0.8 }} />
      <Mancha estilo={{ bottom: -160, right: '12%', width: 440, height: 440, background: '#2C2C2F', filter: 'blur(130px)' }} />
    </>
  );
}

export function ErrorVista({ estado, alEvento }: { estado: EstadoError; alEvento: (e: EventoError) => void }) {
  const nombre = estado.juego?.nombre ?? '';
  if (estado.noCompatible) {
    return (
      <main className={c.vista} aria-label={t.noCompatible}>
        <Fondo />
        <Cristal como="section" className={c.variante}>
          <div className={c.juego}>
            <div aria-hidden="true" className={c.miniatura} />
            <div>
              <h1 className={c.nombre}>
                <AlCargar listo={estado.juego !== null} ancho={180} alto={22}>{nombre}</AlCargar>
              </h1>
              <span className={c.marca}>
                <span aria-hidden="true" className={c.anillo} />
                {t.noCompatible}
              </span>
            </div>
          </div>
          <p className={c.texto}>{t.noCompatibleTexto}</p>
          <div className={c.botones}>
            <BotonSecundario className={c.ocultar} onClick={() => alEvento({ tipo: 'ocultar' })}>
              {t.ocultar}
            </BotonSecundario>
            <button type="button" className={c.avisar} aria-pressed={estado.avisar} onClick={() => alEvento({ tipo: 'avisar' })}>
              {t.avisar}
            </button>
          </div>
        </Cristal>
      </main>
    );
  }
  const fallback = estado.perfil?.translator_fallback ?? null;
  const pasos: { paso: Paso; titulo: string; ayuda: string; boton: string; deshabilitado?: boolean }[] = [
    { paso: 'motor', titulo: t.motor, ayuda: fallback ? t.motorAyuda(es.traductor[fallback]) : '', boton: t.probar, deshabilitado: !fallback },
    { paso: 'verificar', titulo: t.verificar, ayuda: t.verificarAyuda, boton: t.verificarBoton },
    { paso: 'restablecer', titulo: t.restablecer, ayuda: t.restablecerAyuda, boton: t.restablecerBoton },
  ];
  return (
    <main className={c.vista} aria-label={t.etiqueta}>
      <Fondo />
      <Cristal como="section" className={c.panel}>
        <div className={c.arriba}>
          <BotonIcono etiqueta={es.comun.volverBiblioteca} onClick={() => alEvento({ tipo: 'volver' })}>
            {Iconos.volver}
          </BotonIcono>
          <span className={c.etiqueta}>{t.etiqueta}</span>
        </div>
        <div className={c.cabeza}>
          <Confundido />
          <div className={c.textos}>
            <h1 className={c.titulo}>
              <AlCargar listo={estado.juego !== null} ancho="min(420px, 80%)" alto={40}>{t.titulo(nombre)}</AlCargar>
            </h1>
            <p className={c.subtitulo}>{t.subtitulo}</p>
          </div>
        </div>
        <ol className={c.pasos}>
          {pasos.map((p, i) => (
            <li key={p.paso} className={c.paso}>
              <span aria-hidden="true" className={`${c.numero} ${i === 0 ? c.primero : ''}`}>
                {estado.hechos.includes(p.paso) ? Iconos.check : i + 1}
              </span>
              <div className={c.pasoTexto}>
                <div className={c.pasoTitulo}>{p.titulo}</div>
                {p.ayuda && <div className={c.pasoAyuda}>{p.ayuda}</div>}
              </div>
              <BotonSecundario className={c.pasoBoton} disabled={p.deshabilitado} aria-label={`${p.boton}: ${p.titulo}`} onClick={() => alEvento({ tipo: 'paso', paso: p.paso })}>
                {p.boton}
              </BotonSecundario>
            </li>
          ))}
        </ol>
        <div className={c.acciones}>
          <BotonPrimario className={c.reintentar} onClick={() => alEvento({ tipo: 'reintentar' })}>
            {t.reintentar}
          </BotonPrimario>
          <BotonSecundario className={c.copiar} onClick={() => alEvento({ tipo: 'copiar' })}>
            {t.copiar}
          </BotonSecundario>
        </div>
      </Cristal>
    </main>
  );
}
