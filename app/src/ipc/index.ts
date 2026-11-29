// 12.3: único módulo que llama a @tauri-apps/api. Las vistas solo usan estas funciones.
import { invoke } from '@tauri-apps/api/core';

export const ipc = {
  invoke,
};
