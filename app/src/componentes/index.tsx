// 5.4: componentes compartidos. Sin estado propio salvo lo visual; los textos llegan por props.
import type { ButtonHTMLAttributes, CSSProperties, ReactNode, SyntheticEvent } from 'react';
import { useState } from 'react';
import { Link, useLocation } from 'react-router';
import type { VeredictoJuego } from '../ipc';
import { es } from '../textos/es';
import c from './componentes.module.css';

export function Cristal({ como: Etiqueta = 'div', className = '', style, children, ...resto }: { como?: 'div' | 'section' | 'aside' | 'nav'; className?: string; style?: CSSProperties; children?: ReactNode; 'aria-label'?: string }) {
  return (
    <Etiqueta className={`glass ${className}`} style={style} {...resto}>
      {children}
    </Etiqueta>
  );
}

/// Manchas difusas de fondo (5.3), decorativas.
///
/// Pedido del usuario (fondo negro detrás del buscador al volver de Ajustes): con `filter: blur`
/// WebKit pone la mancha en su propia capa y el desenfoque de `.glass` a veces la deja de ver. El
/// mismo círculo difuso se dibuja con un degradado radial: la caja crece el radio del desenfoque y
/// el color es sólido hasta donde el desenfoque empezaba a difuminarlo. La franja recta
/// (`borderRadius: 0`) conserva su filtro.
export function Mancha({ estilo }: { estilo: CSSProperties }) {
  const { filter, background, width, height, ...resto } = estilo;
  const blur = Number(/blur\((\d+)px\)/.exec(String(filter ?? ''))?.[1] ?? NaN);
  if (!blur || estilo.borderRadius === 0 || typeof width !== 'number' || typeof height !== 'number') {
    return <div aria-hidden="true" className={c.fondo} style={estilo} />;
  }
  const radio = Math.min(width, height) / 2;
  const solido = Math.round((Math.max(0, radio - blur) / (radio + blur)) * 100);
  return (
    <div
      aria-hidden="true"
      className={c.fondo}
      style={{ ...resto, width: width + 2 * blur, height: height + 2 * blur, margin: -blur, background: `radial-gradient(closest-side, ${String(background)} ${solido}%, transparent)` }}
    />
  );
}

type Boton = ButtonHTMLAttributes<HTMLButtonElement>;

export function BotonPrimario({ className = '', ...p }: Boton) {
  return <button type="button" className={`${c.primario} ${className}`} {...p} />;
}

export function BotonSecundario({ className = '', ...p }: Boton) {
  return <button type="button" className={`glass ${c.secundario} ${className}`} {...p} />;
}

export function BotonIcono({ etiqueta, children, className = '', ...p }: Boton & { etiqueta: string }) {
  return (
    <button type="button" aria-label={etiqueta} className={`glass ${c.icono} ${className}`} {...p}>
      {children}
    </button>
  );
}

export function Chips<T extends string>({ opciones, activo, alElegir }: { opciones: readonly T[]; activo: T; alElegir: (o: T) => void }) {
  return (
    <div role="group" aria-label={es.biblioteca.filtrar} className={c.chips}>
      {opciones.map((o) => (
        <button key={o} type="button" aria-pressed={o === activo} className={`glass ${c.chip}`} onClick={() => alElegir(o)}>
          {o}
        </button>
      ))}
    </div>
  );
}

export function PuntoVeredicto({ veredicto }: { veredicto: VeredictoJuego | null }) {
  return <span aria-hidden="true" className={`${c.punto} ${veredicto ? c[`v_${veredicto}`] : c.v_no_compatible}`} />;
}

/// Las carátulas vienen de la CDN de Steam; en pruebas y capturas no se piden (resultado fijo).
const PORTADAS = import.meta.env.MODE !== 'e2e' && import.meta.env.MODE !== 'test';

/// Carátula de Steam de un juego que no la trae en `portada` (biblioteca 600 × 900).
export function portadaPorAppid(appid: number): string {
  return `https://cdn.cloudflare.steamstatic.com/steam/apps/${appid}/library_600x900.jpg`;
}

/// Pedido del usuario (imagen precisa): primero la de `appinfo.vdf` de Steam, que en los juegos
/// recientes lleva un hash en la ruta; si falla, la del appid; si también falla, el gris de 5.5.
function siFalla(e: SyntheticEvent<HTMLImageElement>, appid: number) {
  e.currentTarget.src = portadaPorAppid(appid);
}

/// Pedido del usuario: un bloque con brillo mientras algo carga.
export function Esqueleto({ ancho, alto, redondeo, className = '' }: { ancho?: number | string; alto: number | string; redondeo?: number; className?: string }) {
  return <span aria-hidden="true" className={`esqueleto ${className}`} style={{ width: ancho, height: alto, borderRadius: redondeo }} />;
}

/// Lo que está cargando: `children` con aparición suave cuando `listo`, si no su esqueleto.
export function AlCargar({ listo, ancho, alto, redondeo, children }: { listo: boolean; ancho?: number | string; alto: number | string; redondeo?: number; children: ReactNode }) {
  return listo ? <span className="aparecer">{children}</span> : <Esqueleto ancho={ancho} alto={alto} redondeo={redondeo} />;
}

/// Tarjeta de juego mientras carga la lista.
export function TarjetaEsqueleto() {
  return (
    <div aria-hidden="true" className={c.tarjeta}>
      <Esqueleto alto="100%" className={c.portadaEsqueleto} />
    </div>
  );
}

/// Portada con su esqueleto hasta que la imagen llega, y aparición suave.
function Portada({ appid, portada }: { appid: number; portada?: string | null }) {
  const [lista, setLista] = useState(false);
  const [falla, setFalla] = useState(false);
  if (falla) return null;
  return (
    <>
      {!lista && <Esqueleto alto="100%" className={c.portadaEsqueleto} />}
      <img
        className={`${c.portada} ${lista ? c.portadaLista : ''}`}
        src={portada ?? portadaPorAppid(appid)}
        alt=""
        loading="lazy"
        onLoad={() => setLista(true)}
        onError={(e) => (e.currentTarget.src !== portadaPorAppid(appid) ? siFalla(e, appid) : setFalla(true))}
      />
    </>
  );
}

export function TarjetaJuego({ appid, nombre, portada, estado, veredicto, alAbrir, alInstalar, conPortada = true }: { appid: number; nombre: string; portada?: string | null; estado: string | null; veredicto: VeredictoJuego | null; alAbrir?: () => void; alInstalar?: () => void; conPortada?: boolean }) {
  conPortada = conPortada && PORTADAS;
  const contenido = (
    <>
      {conPortada && <Portada appid={appid} portada={portada} />}
      <div className={`glass ${c.placa}`}>
        <span className={c.placaNombre}>{nombre}</span>
        {estado && (
          <span className={c.placaEstado}>
            <PuntoVeredicto veredicto={veredicto} />
            {estado}
          </span>
        )}
        {alInstalar && (
          <button type="button" className={c.instalar} onClick={alInstalar}>
            {es.noInstalados.instalar}
          </button>
        )}
      </div>
    </>
  );
  return alAbrir ? (
    <button type="button" className={c.tarjeta} onClick={alAbrir} aria-label={nombre}>
      {contenido}
    </button>
  ) : (
    <div className={c.tarjeta}>{contenido}</div>
  );
}

export function Interruptor({ etiqueta, activo, alCambiar }: { etiqueta: string; activo: boolean; alCambiar: (v: boolean) => void }) {
  return (
    <button type="button" aria-label={etiqueta} aria-pressed={activo} className={c.interruptor} onClick={() => alCambiar(!activo)}>
      <span className={c.perilla} />
    </button>
  );
}

export function Selector<T extends string>({ etiqueta, valor, opciones, alCambiar, deshabilitadas = [] }: { etiqueta: string; valor: T; opciones: { valor: T; texto: string }[]; alCambiar: (v: T) => void; deshabilitadas?: T[] }) {
  return (
    <label style={{ display: 'flex' }}>
      <span className="sr">{etiqueta}</span>
      <select className={c.selector} value={valor} onChange={(e) => alCambiar(e.target.value as T)}>
        {opciones.map((o) => (
          <option key={o.valor} value={o.valor} disabled={deshabilitadas.includes(o.valor)}>
            {o.texto}
          </option>
        ))}
      </select>
    </label>
  );
}

export function FilaAjuste({ titulo, ayuda, children }: { titulo: string; ayuda?: string; children?: ReactNode }) {
  return (
    <div className={c.fila}>
      <div>
        <div className={c.filaTitulo}>{titulo}</div>
        {ayuda && <div className={c.filaAyuda}>{ayuda}</div>}
      </div>
      {children}
    </div>
  );
}

export function Progreso({ etiqueta, porcentaje }: { etiqueta: string; porcentaje: number }) {
  const p = Math.max(0, Math.min(100, Math.round(porcentaje)));
  return (
    <div role="progressbar" aria-label={etiqueta} aria-valuenow={p} aria-valuemin={0} aria-valuemax={100} className={c.progreso}>
      <div className={c.progresoRelleno} style={{ width: `${p}%` }} />
    </div>
  );
}

export function Metrica({ etiqueta, valor }: { etiqueta: string; valor: string }) {
  return (
    <div className={`glass ${c.metrica}`}>
      <div className={c.metricaEtiqueta}>{etiqueta}</div>
      <div className={c.metricaValor}>{valor}</div>
    </div>
  );
}

export const Iconos = {
  volver: (
    <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
      <path d="M15 18l-6-6 6-6" />
    </svg>
  ),
  jugar: (
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
      <path d="M7 4.5v15a1 1 0 0 0 1.5.86l12-7.5a1 1 0 0 0 0-1.72l-12-7.5A1 1 0 0 0 7 4.5z" />
    </svg>
  ),
  ajustes: (
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
      <path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12" />
      <circle cx="16" cy="6" r="2" />
      <circle cx="10" cy="12" r="2" />
      <circle cx="18" cy="18" r="2" />
    </svg>
  ),
  check: (
    <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="3.2" strokeLinecap="round">
      <path d="M5 12l5 5 9-10" />
    </svg>
  ),
  marcador: (
    <svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
      <path d="M6 3h12v18l-6-4-6 4z" />
    </svg>
  ),
  buscar: (
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
      <circle cx="11" cy="11" r="7" />
      <path d="m20 20-3.5-3.5" />
    </svg>
  ),
  pausa: (
    <svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24" fill="currentColor">
      <rect x="6" y="5" width="4" height="14" rx="1" />
      <rect x="14" y="5" width="4" height="14" rx="1" />
    </svg>
  ),
  siguiente: (
    <svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
      <path d="M9 6l6 6-6 6" />
    </svg>
  ),
};

/// Logo del control (0-marca.html).
export function Logo({ tamano = 26, etiqueta }: { tamano?: number; etiqueta?: string }) {
  return (
    <svg role={etiqueta ? 'img' : undefined} aria-label={etiqueta} aria-hidden={etiqueta ? undefined : true} width={tamano} height={tamano} viewBox="0 0 120 120">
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
      <rect x="50" y="50" width="7" height="14" rx="3.5" fill="#0A0A0B" />
      <rect x="63" y="50" width="7" height="14" rx="3.5" fill="#0A0A0B" />
    </svg>
  );
}

/// Barra inferior de V2 (5.2).
export function BarraInferior({ alJugarUltimo }: { alJugarUltimo: () => void }) {
  const { pathname } = useLocation();
  return (
    <nav aria-label={es.barra.principal} className={`glass ${c.barra}`}>
      <Link to="/biblioteca" aria-label={es.barra.biblioteca} aria-current={pathname === '/biblioteca' ? 'page' : undefined} className={c.barraBoton}>
        <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
          <path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" />
        </svg>
      </Link>
      <button type="button" aria-label={es.barra.jugarUltimo} className={`glass ${c.barraCentro}`} onClick={alJugarUltimo}>
        <svg aria-hidden="true" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
          <path d="M6 11h4M8 9v4M15 12h.01M18 10h.01" />
          <path d="M17.3 5H6.7a4 4 0 0 0-4 3.6l-.6 6.2A3 3 0 0 0 5 18c1 0 1.5-.5 2-1l1.4-1.4A2 2 0 0 1 9.8 15h4.4a2 2 0 0 1 1.4.6L17 17c.5.5 1 1 2 1a3 3 0 0 0 3-3.2l-.7-6.2A4 4 0 0 0 17.3 5z" />
        </svg>
      </button>
      <Link to="/ajustes" aria-label={es.barra.ajustes} aria-current={pathname === '/ajustes' ? 'page' : undefined} className={c.barraBoton}>
        <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
          <path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0" />
          <circle cx="16" cy="6" r="2" />
          <circle cx="10" cy="12" r="2" />
          <circle cx="18" cy="18" r="2" />
        </svg>
      </Link>
    </nav>
  );
}
