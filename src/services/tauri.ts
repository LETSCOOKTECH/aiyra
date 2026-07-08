import { invoke as tauriInvoke, InvokeArgs } from '@tauri-apps/api/core';

/**
 * Wrapper around Tauri's invoke to centralize error handling and logging.
 */
export async function invoke<T>(cmd: string, args?: InvokeArgs): Promise<T> {
  try {
    return await tauriInvoke<T>(cmd, args);
  } catch (error) {
    console.error(`[IPC Error] ${cmd}:`, error);
    throw error;
  }
}
