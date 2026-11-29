import { Cristal, Iconos, Logo, Mancha, Progreso } from '../../componentes';
import { es } from '../../textos/es';
import c from './Bienvenida.module.css';
import type { EstadoBienvenida, EstadoPaso, EventoBienvenida } from './useBienvenida';

const t = es.bienvenida;

function Marca({ paso }: { paso: EstadoPaso }) {
  if (paso === 'hecho') return <span aria-hidden="true" className={c.hecho}>{Iconos.check}</span>;
  if (paso === 'en_curso') return <span aria-hidden="true" className={c.girando} />;
  return <span aria-hidden="true" className={c.pendiente} />;
}

function Paso({ paso, texto }: { paso: EstadoPaso; texto: string }) {
  const clase = paso === 'hecho' ? c.nombre : paso === 'en_curso' ? c.nombreActivo : c.nombrePendiente;
  return (
    <div className={c.paso}>
      <Marca paso={paso} />
      <span className={clase}>{texto}</span>
    </div>
  );
}

export function BienvenidaVista({ estado, alEvento }: { estado: EstadoBienvenida; alEvento: (e: EventoBienvenida) => void }) {
  return (
    <main className={c.vista} aria-label={es.app.nombre}>
      <Mancha estilo={{ top: '12%', left: '50%', transform: 'translateX(-60%)', width: 520, height: 520, background: '#48484C', filter: 'blur(150px)', opacity: 0.7 }} />
      <Mancha estilo={{ bottom: -120, right: '10%', width: 360, height: 360, background: '#2E2E31', filter: 'blur(120px)' }} />
      <Cristal className={c.panel}>
        <span className={c.logo}>
          <Logo tamano={104} etiqueta={es.comun.logo} />
        </span>
        <div className={c.titulos}>
          <h1 className={c.titulo}>
            {t.titulo1}
            <br />
            {t.titulo2}
          </h1>
          <p className={c.subtitulo}>{t.subtitulo}</p>
        </div>
        <div className={c.pasos}>
          <Paso paso={estado.entorno} texto={t.entorno} />
          {estado.steam === 'en_curso' ? (
            <div className={`glass ${c.pasoActivo}`}>
              <div className={c.filaPaso}>
                <Marca paso="en_curso" />
                <span className={c.nombreActivo}>{t.instalando}</span>
                <span className={c.pct}>{estado.porcentajeSteam}%</span>
              </div>
              <Progreso etiqueta={t.progreso} porcentaje={estado.porcentajeSteam} />
            </div>
          ) : (
            <Paso paso={estado.steam} texto={t.instalando} />
          )}
          <Paso paso={estado.sesion} texto={t.sesion} />
        </div>
        {estado.error && <p className={c.error} role="alert">{estado.error}</p>}
        <button type="button" className={c.comenzar} disabled={estado.steam !== 'hecho'} onClick={() => alEvento({ tipo: 'comenzar' })}>
          <span aria-hidden="true" className={c.flecha}>
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round">
              <path d="M6 6l6 6-6 6M13 6l6 6-6 6" />
            </svg>
          </span>
          <span className={c.comenzarTexto}>{t.comenzar}</span>
        </button>
        <p className={c.nota}>{t.nota}</p>
      </Cristal>
    </main>
  );
}

