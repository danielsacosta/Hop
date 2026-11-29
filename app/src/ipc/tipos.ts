// Generado por `cargo xtask schemas` desde hop-model. No se edita a mano (spec 12.5).

export type ErrorSalida = { code: string, message: string, };

export type Version = { version: string, };

export type Feature = { id: string, espacio: string, bloqueante: boolean, };

export type Traductor = "dxvk" | "dxmt" | "d3dmetal";

export type Componente = { nombre: string, version: string, url: string, sha256: string, 
/**
 * Carpeta dentro del stack donde se extrae.
 */
destino: string, };

export type Stack = { id: string, wine: string, traductor: Traductor, version_traductor: string, 
/**
 * Ruta del binario `wine`, relativa a la carpeta del stack.
 */
wine_bin: string, componentes: Array<Componente>, };

export type StackList = { stacks: Array<Stack>, };

export type StackInstall = { stack: Stack, 
/**
 * `true` si ya estaba instalado: un stack nunca se reinstala ni se edita (Regla 4).
 */
ya_estaba: boolean, };
