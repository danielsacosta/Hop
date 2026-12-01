import { BotonIcono, Chips, Iconos, Mancha, TarjetaEsqueleto, TarjetaJuego } from '../../componentes';
import { textoVeredicto } from '../../componentes/formato';
import { es } from '../../textos/es';
import c from './NoInstalados.module.css';
import type { EstadoNoInstalados, EventoNoInstalados } from './useNoInstalados';

const t = es.noInstalados;

export function NoInstaladosVista({ estado, alEvento }: { estado: EstadoNoInstalados; alEvento: (e: EventoNoInstalados) => void }) {
  return (
    <main className={c.vista} aria-label={t.titulo}>
      <Mancha estilo={{ top: -160, right: '10%', width: 520, height: 520, background: '#424246', filter: 'blur(150px)', opacity: 0.8 }} />
      <Mancha estilo={{ bottom: -180, left: '8%', width: 460, height: 460, background: '#2C2C2F', filter: 'blur(130px)' }} />
      <div className={c.contenido}>
        <div className={c.cabecera}>
          <BotonIcono etiqueta={es.comun.volverBiblioteca} onClick={() => alEvento({ tipo: 'volver' })}>
            {Iconos.volver}
          </BotonIcono>
          <div>
            <h1 className={c.titulo}>{t.titulo}</h1>
            <p className={c.subtitulo}>{t.subtitulo}</p>
          </div>
        </div>
        <Chips opciones={t.chips} activo={estado.chip} alElegir={(chip) => alEvento({ tipo: 'chip', chip })} />
        {estado.error && <p className={c.error} role="alert">{estado.error}</p>}
        <div className={`${c.rejilla} ${estado.cargando ? '' : 'aparecer'}`} aria-busy={estado.cargando}>
          {estado.cargando && Array.from({ length: 6 }, (_, i) => <TarjetaEsqueleto key={i} />)}
          {estado.juegos.map((j) => (
            <TarjetaJuego
              key={j.appid}
              appid={j.appid}
              nombre={j.nombre}
              portada={j.portada}
              estado={textoVeredicto(j)}
              veredicto={j.veredicto}
              alInstalar={j.veredicto === 'no_compatible' || estado.pedidos.includes(j.appid) ? undefined : () => alEvento({ tipo: 'instalar', appid: j.appid })}
            />
          ))}
        </div>
        <p className={c.nota}>{t.nota}</p>
      </div>
    </main>
  );
}
