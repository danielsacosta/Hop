import { AlCargar, BotonPrimario, BotonSecundario, Cristal, Mancha } from '../../componentes';
import { duracion } from '../../componentes/formato';
import { es } from '../../textos/es';
import c from './Ejecucion.module.css';
import type { EstadoEjecucion, EventoEjecucion } from './useEjecucion';

const t = es.ejecucion;

function Valor({ etiqueta, valor }: { etiqueta: string; valor: string }) {
  return (
    <div className={c.metrica}>
      <div className={c.etiqueta}>{etiqueta}</div>
      <div className={c.valor}>{valor}</div>
    </div>
  );
}

export function EjecucionVista({ estado, alEvento }: { estado: EstadoEjecucion; alEvento: (e: EventoEjecucion) => void }) {
  const r = estado.corrida;
  const m = r?.muestras.at(-1);
  // P4: con DXVK, del reporte de MoltenVK de la última muestra; una sonda los mide ella misma.
  const medidos = m?.fps ?? r?.sonda?.fps_p50 ?? null;
  const fps = medidos ? String(Math.round(medidos)) : '—';
  const cpu = m ? `${Math.round(m.cpu)}%` : '—';
  const memoria = m ? `${(m.rss_kb / 1024 / 1024).toFixed(1).replace('.', ',')} GB` : '—';
  return (
    <main className={c.vista} aria-label={t.jugando}>
      <div aria-hidden="true" className={c.capa} />
      <Mancha estilo={{ top: '10%', left: '30%', width: 560, height: 560, background: '#5A5A5F', filter: 'blur(160px)', opacity: 0.7 }} />
      <Mancha estilo={{ bottom: -160, right: '8%', width: 420, height: 420, background: '#2E2E31', filter: 'blur(130px)' }} />
      <Cristal className={c.panel}>
        <div className={c.cabeza}>
          <div aria-hidden="true" className={c.miniatura} />
          <div className={c.textos}>
            <span className={c.estado}>
              <span aria-hidden="true" className={c.punto} />
              {t.jugando}
            </span>
            <h1 className={c.titulo}>
              <AlCargar listo={estado.juego !== null || Boolean(estado.error)} ancho={300} alto={44}>{estado.juego?.nombre ?? ''}</AlCargar>
            </h1>
            <span className={c.sesion}>{t.sesion(duracion(r ? estado.ahora - r.inicio : 0))}</span>
          </div>
        </div>
        {estado.error && <p className={c.error} role="alert">{estado.error}</p>}
        <div className={c.metricas}>
          <Valor etiqueta={t.fps} valor={fps} />
          <Valor etiqueta={t.cpu} valor={cpu} />
          <Valor etiqueta={t.memoria} valor={memoria} />
        </div>
        <div className={c.botones}>
          <BotonPrimario className={c.volver} disabled={!r} onClick={() => alEvento({ tipo: 'volverAlJuego' })}>
            {t.volver}
          </BotonPrimario>
          <BotonSecundario className={c.forzar} disabled={!r} onClick={() => alEvento({ tipo: 'forzar' })}>
            {t.forzar}
          </BotonSecundario>
        </div>
        <p className={c.aviso}>{t.aviso}</p>
      </Cristal>
    </main>
  );
}
