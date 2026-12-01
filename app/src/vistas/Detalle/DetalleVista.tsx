import { BotonIcono, BotonPrimario, BotonSecundario, Cristal, Esqueleto, Iconos, Mancha, Metrica } from '../../componentes';
import { cuando, gb, horas, textoVeredicto } from '../../componentes/formato';
import { es } from '../../textos/es';
import c from './Detalle.module.css';
import type { EstadoDetalle, EventoDetalle } from './useDetalle';

const t = es.detalle;

export function DetalleVista({ estado, alEvento }: { estado: EstadoDetalle; alEvento: (e: EventoDetalle) => void }) {
  const { juego, perfil } = estado;
  const etiqueta = [juego?.desarrollador, juego?.genero].filter(Boolean).join(' · ');
  return (
    <main className={c.vista} aria-label={juego?.nombre ?? es.app.nombre}>
      <div aria-hidden="true" className={c.banda} />
      <Mancha estilo={{ top: 40, right: '12%', width: 420, height: 420, background: '#66666B', filter: 'blur(110px)' }} />
      <Mancha estilo={{ top: 300, left: 0, right: 0, height: 160, borderRadius: 0, background: '#0A0A0B', filter: 'blur(40px)' }} />
      <div className={c.contenido}>
        <div className={c.arriba}>
          <BotonIcono etiqueta={es.comun.volverBiblioteca} onClick={() => alEvento({ tipo: 'volver' })}>
            {Iconos.volver}
          </BotonIcono>
          <BotonIcono etiqueta={t.favorito} aria-pressed={juego?.favorito ?? false} className={c.favorito} onClick={() => alEvento({ tipo: 'favorito' })}>
            {Iconos.marcador}
          </BotonIcono>
        </div>
        {estado.error && <p className={c.error} role="alert">{estado.error}</p>}
        {!juego && !estado.error && (
          <div className={c.cabeza} aria-busy="true">
            <Esqueleto ancho={160} alto={30} redondeo={15} />
            <Esqueleto ancho="min(520px, 80%)" alto={64} redondeo={16} />
            <div className={c.botones}>
              <Esqueleto ancho={150} alto={54} redondeo={27} />
              <Esqueleto ancho={190} alto={54} redondeo={27} />
            </div>
          </div>
        )}
        {juego && (
          <>
            <div className={`${c.cabeza} aparecer`}>
              {etiqueta && <span className={`glass ${c.etiqueta}`}>{etiqueta}</span>}
              <h1 className={c.titulo}>{juego.nombre}</h1>
              <div className={c.botones}>
                <BotonPrimario className={c.jugar} onClick={() => alEvento({ tipo: 'jugar' })}>
                  {Iconos.jugar}
                  {t.jugar}
                </BotonPrimario>
                <BotonSecundario className={c.ajustes} onClick={() => alEvento({ tipo: 'ajustes' })}>
                  {Iconos.ajustes}
                  {t.ajustes}
                </BotonSecundario>
              </div>
            </div>
            <div className={`${c.datos} aparecer`}>
              <div className={c.metricas}>
                <Metrica etiqueta={t.tiempo} valor={`${horas(juego.minutos_jugados)} h`} />
                <Metrica etiqueta={t.ultima} valor={cuando(juego.ultima_vez, estado.ahora) || '—'} />
                <Metrica etiqueta={t.tamano} valor={`${gb(juego.tamano_bytes)} GB`} />
              </div>
              <Cristal como="aside" className={c.panel}>
                {textoVeredicto(juego) && (
                  <div className={c.panelVeredicto}>
                    <span aria-hidden="true" className={c.puntoGrande} />
                    {textoVeredicto(juego)}
                  </div>
                )}
                {perfil && (
                  <div className={c.filas}>
                    <div className={c.fila}>
                      <span>{t.graficos}</span>
                      <span>{es.traductor[perfil.translator]}</span>
                    </div>
                    {perfil.directx !== null && (
                      <div className={c.fila}>
                        <span>{t.directx}</span>
                        <span>{perfil.directx}</span>
                      </div>
                    )}
                    <div className={c.fila}>
                      <span>{t.configuracion}</span>
                      <span>{perfil.personalizado ? t.personalizada : t.automatica}</span>
                    </div>
                  </div>
                )}
              </Cristal>
            </div>
          </>
        )}
      </div>
    </main>
  );
}
