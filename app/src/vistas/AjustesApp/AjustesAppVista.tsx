import { AlCargar, BotonIcono, BotonSecundario, Cristal, FilaAjuste, Iconos, Interruptor, Mancha, Selector } from '../../componentes';
import { gb } from '../../componentes/formato';
import { es } from '../../textos/es';
import c from './AjustesApp.module.css';
import type { EstadoAjustesApp, EventoAjustesApp } from './useAjustesApp';

const t = es.ajustesApp;

/// «daniel_acosta» → «DA».
export function iniciales(usuario: string): string {
  return usuario
    .split(/[\s_.-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p.charAt(0).toUpperCase())
    .join('');
}

function porcentaje(parte: number, total: number): string {
  return total > 0 ? `${(parte / total) * 100}%` : '0%';
}

export function AjustesAppVista({ estado, alEvento }: { estado: EstadoAjustesApp; alEvento: (e: EventoAjustesApp) => void }) {
  const cuenta = estado.steam?.sesion ?? null;
  const a = estado.ajustes;
  const d = estado.almacenamiento;
  return (
    <main className={c.vista} aria-label={t.titulo}>
      <Mancha estilo={{ top: -160, right: '10%', width: 520, height: 520, background: '#424246', filter: 'blur(150px)', opacity: 0.8 }} />
      <Mancha estilo={{ bottom: -180, left: '8%', width: 460, height: 460, background: '#2C2C2F', filter: 'blur(130px)' }} />
      <div className={c.cabecera}>
        <BotonIcono etiqueta={es.comun.volverBiblioteca} onClick={() => alEvento({ tipo: 'volver' })}>
          {Iconos.volver}
        </BotonIcono>
        <h1 className={c.titulo}>{t.titulo}</h1>
      </div>
      {estado.error && <p className={c.error} role="alert">{estado.error}</p>}
      <div className={c.rejilla}>
        <div className={c.columna}>
          <section className={c.seccion} aria-labelledby="aj-cuenta">
            <h2 id="aj-cuenta" className={c.subtitulo}>{t.cuenta}</h2>
            <Cristal className={c.cuenta}>
              <span aria-hidden="true" className={c.avatar}>{cuenta ? iniciales(cuenta.usuario) : ''}</span>
              <div className={c.usuario}>
                <div className={c.nombre}>
                  <AlCargar listo={estado.steam !== null || Boolean(estado.error)} ancho={120} alto={18}>{cuenta?.usuario ?? ''}</AlCargar>
                </div>
                {cuenta && (
                  <div className={c.conectado}>
                    <span aria-hidden="true" className={c.punto} />
                    {t.conectado}
                  </div>
                )}
              </div>
              <BotonSecundario className={c.boton} disabled={!cuenta} onClick={() => alEvento({ tipo: 'cerrarSesion' })}>
                {t.cerrarSesion}
              </BotonSecundario>
            </Cristal>
          </section>
          <section className={c.seccion} aria-labelledby="aj-compat">
            <h2 id="aj-compat" className={c.subtitulo}>{t.compatibilidad}</h2>
            <Cristal className={c.tarjeta}>
              <FilaAjuste titulo={t.componentes} ayuda={t.componentesAyuda}>
                <BotonSecundario className={c.boton} disabled={estado.buscando} aria-busy={estado.buscando} onClick={() => alEvento({ tipo: 'buscar' })}>
                  {t.buscar}
                </BotonSecundario>
              </FilaAjuste>
              <FilaAjuste titulo={t.auto} ayuda={t.autoAyuda}>
                <Interruptor etiqueta={t.auto} activo={a?.actualizar_auto ?? false} alCambiar={(v) => alEvento({ tipo: 'ajuste', clave: 'actualizar_auto', valor: String(v) })} />
              </FilaAjuste>
            </Cristal>
          </section>
        </div>
        <div className={c.columna}>
          <section className={c.seccion} aria-labelledby="aj-disco">
            <h2 id="aj-disco" className={c.subtitulo}>{t.almacenamiento}</h2>
            <Cristal className={c.disco}>
              <div className={c.total}>
                <span className={c.cifra}>
                  <AlCargar listo={d !== null || Boolean(estado.error)} ancho={110} alto={30}>{d ? t.gb(gb(d.juegos_bytes)) : '—'}</AlCargar>
                </span>
                <span className={c.nota}>{t.usados}</span>
              </div>
              <div role="img" aria-label={t.uso} className={c.barra}>
                <div className={c.barraJuegos} style={{ width: d ? porcentaje(d.juegos_bytes, d.total_bytes) : 0 }} />
                <div className={c.barraComponentes} style={{ width: d ? porcentaje(d.componentes_bytes, d.total_bytes) : 0 }} />
              </div>
              <div className={c.leyenda}>
                <span>
                  <span aria-hidden="true" className={`${c.cuadro} ${c.barraJuegos}`} />
                  {t.juegos}
                </span>
                <span>
                  <span aria-hidden="true" className={`${c.cuadro} ${c.barraComponentes}`} />
                  {t.componentes}
                </span>
              </div>
              <div className={c.carpeta}>
                <div style={{ minWidth: 0 }}>
                  <div className={c.carpetaTitulo}>{t.carpeta}</div>
                  <div className={c.ruta}>{d?.carpeta_juegos ?? ''}</div>
                </div>
                <BotonSecundario className={c.boton} onClick={() => alEvento({ tipo: 'cambiarCarpeta' })}>
                  {t.cambiar}
                </BotonSecundario>
              </div>
            </Cristal>
          </section>
          <section className={c.seccion} aria-labelledby="aj-general">
            <h2 id="aj-general" className={c.subtitulo}>{t.general}</h2>
            <Cristal className={`${c.tarjeta} ${c.general}`}>
              <FilaAjuste titulo={t.idioma}>
                {/* P6: solo español; «English» se habilita cuando exista en.ts. */}
                <Selector
                  etiqueta={t.idioma}
                  valor={(a?.idioma ?? 'es') as 'es' | 'en'}
                  opciones={[
                    { valor: 'es', texto: t.idiomas.es },
                    { valor: 'en', texto: t.idiomas.en },
                  ]}
                  deshabilitadas={['en']}
                  alCambiar={(v) => alEvento({ tipo: 'ajuste', clave: 'idioma', valor: v })}
                />
              </FilaAjuste>
              <FilaAjuste titulo={t.abrirAlIniciar}>
                <Interruptor etiqueta={t.abrirAlIniciar} activo={a?.abrir_al_iniciar ?? false} alCambiar={(v) => alEvento({ tipo: 'ajuste', clave: 'abrir_al_iniciar', valor: String(v) })} />
              </FilaAjuste>
            </Cristal>
          </section>
        </div>
      </div>
    </main>
  );
}
