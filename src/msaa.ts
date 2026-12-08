import { invoke } from '@tauri-apps/api/core';

export interface MsaaSupport {
  device: string;
  counts: number[];
}

/**
 * The MSAA ladder the GPU reports, probed once per session.
 *
 * Two views ask for this now — the recording config needs the ladder for its select, and
 * the settings page prints the adapter name — and each call goes through adapter
 * enumeration in Rust, so they share one promise instead of probing the GPU twice.
 * A failure is cached too: a machine without a usable adapter would otherwise pay the
 * timeout again on every visit, and there is nothing different to learn the second time.
 */
let pending: Promise<MsaaSupport | null> | null = null;

export function getMsaaSupport(): Promise<MsaaSupport | null> {
  if (!pending) {
    pending = invoke<MsaaSupport>('get_msaa_sample_counts').catch(() => null);
  }
  return pending;
}
