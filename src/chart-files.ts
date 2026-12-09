import { invoke } from '@tauri-apps/api/core';
import { platform } from '@tauri-apps/plugin-os';
import { open } from '@tauri-apps/plugin-dialog';
import type { ChartInfo } from './model';

/**
 * Android has no filesystem the webview may read: picking has to go through the
 * native picker, which takes a persistable grant and copies the archive (or the whole
 * folder) into the app's own storage. That real path is the only thing the rest of the
 * backend can open, so it is returned instead of the `content://` URI a dialog would
 * hand back. Desktop keeps the ordinary dialog.
 */
export async function pickChartFiles(directory = false, multiple = false): Promise<string[]> {
  if (platform() === 'android') {
    return await invoke<string[]>('pick_chart_files', { directory, multiple });
  }
  const result = await open({
    directory,
    multiple,
    filters: directory ? undefined : [{ name: 'Chart', extensions: ['zip', 'pez', 'json'] }],
  });
  if (!result) return [];
  return Array.isArray(result) ? result : [result];
}

/** Imports a chart and returns the path the backend can actually reopen. */
export function importChart(path: string): Promise<{ path: string; info: ChartInfo }> {
  return invoke('import_chart', { path });
}
