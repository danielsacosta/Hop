// 12.3: único módulo que llama a @tauri-apps/api. Cada función es un comando de
// hop_model::ipc::COMANDOS con el tipo de salida generado en tipos.ts.
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import type {
  AccionSteam,
  Ajustes,
  Almacenamiento,
  Biblioteca,
  Bottle,
  PerfilResuelto,
  Run,
  StackInstall,
  StackList,
  SteamStatus,
} from './tipos';

export type * from './tipos';

export interface Marcas {
  appid: number;
  favorito: boolean;
  oculto: boolean;
  avisar: boolean;
}

export interface Progreso {
  tarea: string;
  bytes: number;
  total: number | null;
}

export type Marca = 'favorite' | 'hidden' | 'notify';

export const ipc = {
  stackList: () => invoke<StackList>('stack_list'),
  stackInstall: (stackId?: string) => invoke<StackInstall>('stack_install', { stackId }),
  steamStatus: () => invoke<SteamStatus>('steam_status'),
  steamInstall: () => invoke<AccionSteam>('steam_install', { stackId: null }),
  steamLogin: () => invoke<AccionSteam>('steam_login'),
  steamLogout: () => invoke<AccionSteam>('steam_logout'),
  libraryList: () => invoke<Biblioteca>('library_list'),
  libraryInstall: (appid: number) => invoke<AccionSteam>('library_install', { appid }),
  libraryVerify: (appid: number) => invoke<AccionSteam>('library_verify', { appid }),
  librarySet: (appid: number, marca: Marca, valor: boolean) => invoke<Marcas>('library_set', { appid, marca, valor }),
  libraryOpen: (appid: number) => invoke<AccionSteam>('library_open', { appid }),
  profileResolve: (appid: number) => invoke<PerfilResuelto>('profile_resolve', { appid }),
  profileSet: (appid: number, clave: string, valor: string) => invoke<PerfilResuelto>('profile_set', { appid, clave, valor }),
  profileReset: (appid: number) => invoke<PerfilResuelto>('profile_reset', { appid }),
  gameRun: (appid: number) => invoke<Run>('game_run', { appid }),
  sessionStatus: (runId: string) => invoke<Run>('session_status', { runId }),
  sessionFocus: (runId: string) => invoke<Run>('session_focus', { runId }),
  sessionLog: (runId: string) => invoke<{ run_id: string; registro: string }>('session_log', { runId }),
  libraryDownloads: () => invoke<AccionSteam>('library_downloads'),
  libraryReset: (appid: number) => invoke<string[]>('library_reset', { appid }),
  sessionKill: (runId: string) => invoke<Run>('session_kill', { runId }),
  bottleReset: (bottleId: string) => invoke<Bottle>('bottle_reset', { bottleId }),
  settingsGet: () => invoke<Ajustes>('settings_get'),
  settingsSet: (clave: string, valor: string) => invoke<Ajustes>('settings_set', { clave, valor }),
  storage: () => invoke<Almacenamiento>('storage'),
  /// RF-41: selector de carpetas de macOS; null si se cancela.
  elegirCarpeta: async (): Promise<string | null> => {
    const r = await open({ directory: true, multiple: false });
    return typeof r === 'string' ? r : null;
  },
  alProgreso: (f: (p: Progreso) => void): Promise<UnlistenFn> => listen<Progreso>('progreso', (e) => f(e.payload)),
};
