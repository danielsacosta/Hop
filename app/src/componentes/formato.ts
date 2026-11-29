// 5.7: formato de fechas, horas y tamaños en español (coma decimal).
import { es } from '../textos/es';
import type { Juego } from '../ipc';

const DIA = 86400;

/// «Hoy», «Ayer» o «hace {n} días» desde `ahora` (segundos Unix).
export function cuando(t: number | null | undefined, ahora: number): string {
  if (!t) return '';
  const dias = Math.floor(ahora / DIA) - Math.floor(t / DIA);
  if (dias <= 0) return es.fechas.hoy;
  if (dias === 1) return es.fechas.ayer;
  return es.fechas.haceDias(dias);
}

export function horas(minutos: number): number {
  return Math.floor(minutos / 60);
}

/// Bytes → «15 GB» o «3,1 GB» (un decimal solo bajo 10).
export function gb(bytes: number): string {
  const g = bytes / 1e9;
  return g < 10 ? g.toFixed(1).replace('.', ',') : String(Math.round(g));
}

/// Texto del veredicto como lo muestra la tarjeta (5.6).
export function textoVeredicto(j: Pick<Juego, 'veredicto' | 'por_anticheat'>): string | null {
  if (!j.veredicto) return null;
  if (j.veredicto === 'no_compatible' && j.por_anticheat) return es.veredicto.anticheat;
  return es.veredicto[j.veredicto];
}

/// «00:42:13».
export function duracion(seg: number): string {
  const s = Math.max(0, Math.floor(seg));
  const p = (n: number) => String(n).padStart(2, '0');
  return `${p(Math.floor(s / 3600))}:${p(Math.floor((s % 3600) / 60))}:${p(s % 60)}`;
}

/// Ahora en segundos Unix (las pruebas usan temporizadores falsos).
export function ahoraUnix(): number {
  return Math.floor(Date.now() / 1000);
}
