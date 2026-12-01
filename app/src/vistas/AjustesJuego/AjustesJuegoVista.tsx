import { AlCargar, BotonIcono, BotonSecundario, Cristal, FilaAjuste, Iconos, Interruptor, Mancha, Selector } from '../../componentes';
import { textoVeredicto } from '../../componentes/formato';
import type { CanalWine, Traductor } from '../../ipc';
import { es } from '../../textos/es';
import c from './AjustesJuego.module.css';
import type { EstadoAjustesJuego, EventoAjustesJuego } from './useAjustesJuego';

const t = es.ajustesJuego;
const CANALES: CanalWine[] = ['automatica', 'estable', 'experimental'];

export function AjustesJuegoVista({ estado, alEvento }: { estado: EstadoAjustesJuego; alEvento: (e: EventoAjustesJuego) => void }) {
  const { juego, perfil } = estado;
  const veredicto = juego ? textoVeredicto(juego) : null;
  return (
    <main className={c.vista} aria-label={juego ? t.titulo(juego.nombre) : es.app.nombre}>
      <Mancha estilo={{ top: -120, left: '20%', width: 480, height: 480, background: '#424246', filter: 'blur(140px)', opacity: 0.8 }} />
      <Mancha estilo={{ bottom: -160, right: '15%', width: 420, height: 420, background: '#2C2C2F', filter: 'blur(130px)' }} />
      <div className={c.columna}>
        <div className={c.cabecera}>
          <BotonIcono etiqueta={es.comun.volver} onClick={() => alEvento({ tipo: 'volver' })}>
            {Iconos.volver}
          </BotonIcono>
          <div>
            <h1 className={c.titulo}>
              <AlCargar listo={juego !== null || Boolean(estado.error)} ancho={340} alto={36}>{juego ? t.titulo(juego.nombre) : ''}</AlCargar>
            </h1>
            <p className={c.subtitulo}>{t.subtitulo}</p>
          </div>
        </div>
        {estado.error && <p className={c.error} role="alert">{estado.error}</p>}
        {perfil && (
          <>
            {veredicto && (
              <Cristal className={c.estado}>
                <span aria-hidden="true" className={c.estadoMarca}>
                  {Iconos.check}
                </span>
                <div>
                  <div className={c.estadoTitulo}>{veredicto}</div>
                  {!perfil.personalizado && <div className={c.estadoAyuda}>{t.recomendado}</div>}
                </div>
              </Cristal>
            )}
            <Cristal className={c.tarjeta}>
              <FilaAjuste titulo={t.motor} ayuda={t.motorAyuda}>
                <Selector<Traductor>
                  etiqueta={t.motor}
                  valor={perfil.translator}
                  opciones={estado.traductores.map((tr) => ({ valor: tr, texto: es.traductor[tr] + (tr === perfil.translator_recomendado ? t.recomendadoSufijo : '') }))}
                  alCambiar={(valor) => alEvento({ tipo: 'motor', valor })}
                />
              </FilaAjuste>
              <FilaAjuste titulo={t.wine} ayuda={t.wineAyuda}>
                <Selector<CanalWine> etiqueta={t.wine} valor={perfil.wine_canal} opciones={CANALES.map((v) => ({ valor: v, texto: t.canales[v] }))} alCambiar={(valor) => alEvento({ tipo: 'canal', valor })} />
              </FilaAjuste>
              <FilaAjuste titulo={t.fps} ayuda={t.fpsAyuda}>
                <Interruptor etiqueta={t.fps} activo={perfil.show_fps} alCambiar={(valor) => alEvento({ tipo: 'opcion', clave: 'show_fps', valor })} />
              </FilaAjuste>
              <FilaAjuste titulo={t.rendimiento} ayuda={t.rendimientoAyuda}>
                <Interruptor etiqueta={t.rendimiento} activo={perfil.performance_mode} alCambiar={(valor) => alEvento({ tipo: 'opcion', clave: 'performance_mode', valor })} />
              </FilaAjuste>
              <FilaAjuste titulo={t.vsync} ayuda={t.vsyncAyuda}>
                <Interruptor etiqueta={t.vsync} activo={perfil.vsync} alCambiar={(valor) => alEvento({ tipo: 'opcion', clave: 'vsync', valor })} />
              </FilaAjuste>
            </Cristal>
            <div className={c.botones}>
              <BotonSecundario onClick={() => alEvento({ tipo: 'abrirCarpeta' })}>{t.abrirCarpeta}</BotonSecundario>
              <BotonSecundario onClick={() => alEvento({ tipo: 'restablecer' })}>{t.restablecer}</BotonSecundario>
            </div>
          </>
        )}
      </div>
    </main>
  );
}
