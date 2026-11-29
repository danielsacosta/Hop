// 5.6: todos los textos visibles, palabra por palabra. Ningún componente escribe cadenas sueltas.
export const es = {
  app: { nombre: 'Hop' },
} as const;

export type Textos = typeof es;
