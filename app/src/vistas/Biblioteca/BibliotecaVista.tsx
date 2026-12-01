import { BarraInferior, BotonPrimario, BotonSecundario, Chips, Cristal, Iconos, Logo, Mancha, Progreso, TarjetaEsqueleto, TarjetaJuego } from '../../componentes';
import { cuando, horas, textoVeredicto } from '../../componentes/formato';
import { es } from '../../textos/es';
import c from './Biblioteca.module.css';
import type { EstadoBiblioteca, EventoBiblioteca } from './useBiblioteca';

const t = es.biblioteca;

/// «daniel_acosta» → «DA».
export function iniciales(usuario: string): string {
  return usuario
    .split(/[\s_.-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0]?.toUpperCase() ?? '')
    .join('');
}

export function BibliotecaVista({ estado, alEvento }: { estado: EstadoBiblioteca; alEvento: (e: EventoBiblioteca) => void }) {
  const { continuar } = estado;
  return (
    <main className={c.vista} aria-label={t.tusJuegos}>
      <Mancha estilo={{ top: -160, right: -120, width: 560, height: 560, background: '#3A3A3E', filter: 'blur(140px)', opacity: 0.7 }} />
      <Mancha estilo={{ bottom: -200, left: -100, width: 520, height: 520, background: '#2A2A2D', filter: 'blur(140px)', opacity: 0.8 }} />
      <div className={c.contenido}>
        <header className={c.cabecera}>
          <div className={c.marca}>
            <div aria-hidden="true" className={`glass ${c.marcaLogo}`}>
              <Logo tamano={26} />
            </div>
            <span className={c.marcaNombre}>{es.app.nombre}</span>
          </div>
          <div className={c.acciones}>
            <BotonSecundario onClick={() => alEvento({ tipo: 'abrirSteam' })}>
              {t.abrirSteam}
            </BotonSecundario>
            <label className={`glass ${c.buscador}`}>
              {Iconos.buscar}
              <span className="sr">{t.buscarEtiqueta}</span>
              <input type="search" placeholder={t.buscar} value={estado.busqueda} onChange={(e) => alEvento({ tipo: 'buscar', texto: e.target.value })} />
            </label>
            {estado.usuario && (
              <button type="button" aria-label={t.perfil(estado.usuario)} className={`glass ${c.perfil}`} onClick={() => alEvento({ tipo: 'perfil' })}>
                {iniciales(estado.usuario)}
              </button>
            )}
          </div>
        </header>

        {continuar && (
          <Cristal como="section" className={`${c.hero} aparecer`}>
            <div aria-hidden="true" className={c.heroFondo} />
            <div aria-hidden="true" className={c.heroLuz} />
            <div className={c.heroCuerpo}>
              <div className={c.heroTexto}>
                <span className={`glass ${c.etiqueta}`}>{t.continuar}</span>
                <h1 className={c.heroTitulo}>{continuar.nombre}</h1>
                <p className={c.heroDatos}>{t.horasYUltima(horas(continuar.minutos_jugados), cuando(continuar.ultima_vez, estado.ahora).toLowerCase())}</p>
              </div>
              <BotonPrimario onClick={() => alEvento({ tipo: 'abrir', juego: continuar })}>
                {Iconos.jugar}
                {t.jugar}
              </BotonPrimario>
            </div>
          </Cristal>
        )}

        <Chips opciones={t.chips} activo={estado.chip} alElegir={(chip) => alEvento({ tipo: 'chip', chip })} />

        {estado.error && <p className={c.error} role="alert">{estado.error}</p>}

        <div className={c.cuerpo}>
          <section className={c.juegos}>
            <div className={c.juegosCabecera}>
              <h2 className={c.h2}>{t.tusJuegos}</h2>
              <button type="button" className={c.verMas} onClick={() => alEvento({ tipo: 'verNoInstalados' })}>
                {t.instalados(estado.instalados)}
                {Iconos.siguiente}
              </button>
            </div>
            {!estado.cargando && !estado.error && estado.instalados === 0 && (
              <Cristal como="section" aria-label={t.vacioTitulo} className={`${c.vacio} aparecer`}>
                <h3 className={c.vacioTitulo}>{t.vacioTitulo}</h3>
                <p className={c.vacioTexto}>{t.vacioTexto}</p>
                <BotonPrimario onClick={() => alEvento({ tipo: 'verNoInstalados' })}>{t.verNoInstalados}</BotonPrimario>
              </Cristal>
            )}
            <div className={`${c.rejilla} ${estado.cargando ? '' : 'aparecer'}`} aria-busy={estado.cargando}>
              {estado.cargando && Array.from({ length: 8 }, (_, i) => <TarjetaEsqueleto key={i} />)}
              {estado.juegos.map((j) => (
                <TarjetaJuego key={j.appid} appid={j.appid} nombre={j.nombre} portada={j.portada} estado={textoVeredicto(j)} veredicto={j.veredicto} alAbrir={() => alEvento({ tipo: 'abrir', juego: j })} />
              ))}
            </div>
          </section>

          {estado.descargas.length > 0 && (
            <aside className={c.lateral}>
              <h2 className={c.h2}>{t.descargando}</h2>
              <Cristal className={c.descargas}>
                {estado.descargas.map((j) => (
                  <div key={j.appid} className={c.descarga}>
                    <div aria-hidden="true" className={c.miniatura} />
                    <div className={c.descargaCuerpo}>
                      <span className={c.descargaNombre}>{j.nombre}</span>
                      <Progreso etiqueta={t.progresoDe(j.nombre)} porcentaje={j.descarga?.porcentaje ?? 0} />
                    </div>
                    <button type="button" aria-label={t.pausar(j.nombre)} className={`glass ${c.pausa}`} onClick={() => alEvento({ tipo: 'pausar' })}>
                      {Iconos.pausa}
                    </button>
                  </div>
                ))}
              </Cristal>
            </aside>
          )}
        </div>
      </div>
      <BarraInferior alJugarUltimo={() => alEvento({ tipo: 'jugarUltimo' })} />
    </main>
  );
}
