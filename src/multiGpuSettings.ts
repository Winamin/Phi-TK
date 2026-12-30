import { invoke } from '@tauri-apps/api/core';
import type { MultiGpuDeviceRef, MultiGpuSettings, VulkanAdapter, VulkanAdapters, VulkanDeviceType } from './model';

/**
 * Plain-TypeScript helper for the machine-scoped multi-GPU settings stored in
 * `CONFIG_DIR/multi_gpu.json`. No Vue imports: the defaults, sanitizer, serialized
 * save path, probe cache and device-policy selectors are all pure or self-contained.
 */

export const MULTI_GPU_SETTINGS_CHANGED = 'multiGpuSettingsChanged';
export const SLIDER_COMMIT_DEBOUNCE_MS = 300;
export const SAVED_TOAST_COALESCE_MS = 1200;
export const MAX_DISABLED_DEVICE_REFS = 32;

export type MultiGpuCodec = 'h264' | 'hevc';

/**
 * Reproduces today's hard-coded backend constants: enabled, integrated included, no cap,
 * auto primary, 2.0 / 2.5 / 2.0 s schedule, 2 s keyframe, 60 s preflight, profiling off.
 * Never mutated — callers always work on `cloneMultiGpuSettings(DEFAULT_MULTI_GPU_SETTINGS)`.
 */
export const DEFAULT_MULTI_GPU_SETTINGS: Readonly<MultiGpuSettings> = Object.freeze({
  version: 1,
  enabled: true,
  disabledDevices: Object.freeze([]) as unknown as MultiGpuDeviceRef[],
  primaryDevice: null,
  includeIntegrated: true,
  maxDevices: null,
  schedule: Object.freeze({ sampleSeconds: 2.0, primaryChunkSeconds: 2.5, auxChunkSeconds: 2.0 }),
  keyframeIntervalSeconds: 2.0,
  preflightTimeoutSeconds: 60,
  workerProfile: false,
});

/**
 * UI affordance ranges and the hard clamps mirrored from Rust `sanitized()`.
 * `min`/`max`/`step` drive the controls; `hardMin`/`hardMax`/`fallback` drive the
 * sanitizer, so a loaded value outside the slider range round-trips untouched until
 * the user moves the slider. Rust is authoritative; its hard clamps can be looser
 * than the UI (e.g. preflight 10–600 vs UI 10–300).
 */
export const MULTI_GPU_UI_RANGES = {
  schedule: {
    sampleSeconds: { min: 1, max: 5, step: 0.5, hardMin: 0.25, hardMax: 10, fallback: 2.0 },
    primaryChunkSeconds: { min: 1, max: 5, step: 0.5, hardMin: 0.5, hardMax: 10, fallback: 2.5 },
    auxChunkSeconds: { min: 1, max: 5, step: 0.5, hardMin: 0.5, hardMax: 10, fallback: 2.0 },
  },
  keyframeIntervalSeconds: { min: 1, max: 10, step: 1, hardMin: 1, hardMax: 10, fallback: 2.0 },
  /** UI range 10–300; Rust hard clamp is 10–600 (a hand-edited 301–600 displays as-is, narrows on next edit). */
  preflightTimeoutSeconds: { min: 10, max: 300, step: 10, hardMin: 10, hardMax: 600, fallback: 60 },
  /** Select options; values are the strings '2','3','4','6','8'. `null` (Auto) is the first option. */
  maxDevicesOptions: [2, 3, 4, 6, 8] as const,
  maxDevicesHardMin: 2,
  maxDevicesHardMax: 16,
} as const;

/* ===== Primitive guards ===== */

function isRecord(x: unknown): x is Record<string, unknown> {
  return typeof x === 'object' && x !== null && !Array.isArray(x);
}

function clamp(v: number, lo: number, hi: number): number {
  return Math.min(hi, Math.max(lo, v));
}

function toU32(v: unknown): number | null {
  if (typeof v !== 'number' || !Number.isFinite(v)) return null;
  const n = Math.trunc(v);
  return n >= 0 && n <= 0xffffffff ? n : null;
}

function toFiniteNumber(v: unknown): number | null {
  return typeof v === 'number' && Number.isFinite(v) ? v : null;
}

/** Mirrors Rust `MAX_DEVICE_NAME_CHARS` (Unicode scalar values). */
export const MAX_DEVICE_NAME_CHARS = 256;
/** C0/C1 control characters (Unicode category Cc), matching Rust `char::is_control()`. */
const CONTROL_CHARS = /\p{Cc}/gu;

/** Mirrors Rust `sanitize_device_ref`: strip control characters, then cap code points. */
function sanitizeDeviceName(raw: unknown): string {
  if (typeof raw !== 'string') return '';
  return Array.from(raw.replace(CONTROL_CHARS, '')).slice(0, MAX_DEVICE_NAME_CHARS).join('');
}

function sanitizeDeviceRef(raw: unknown): MultiGpuDeviceRef | null {
  if (!isRecord(raw)) return null;
  const index = toU32(raw.index);
  const vendorId = toU32(raw.vendorId);
  const deviceId = toU32(raw.deviceId);
  if (index === null || vendorId === null || deviceId === null) return null;
  return { index, vendorId, deviceId, name: sanitizeDeviceName(raw.name) };
}

function cloneDeviceRef(r: MultiGpuDeviceRef): MultiGpuDeviceRef {
  return { index: r.index, vendorId: r.vendorId, deviceId: r.deviceId, name: r.name };
}

function sameDeviceRef(a: MultiGpuDeviceRef | null, b: MultiGpuDeviceRef | null): boolean {
  if (a === null || b === null) return a === b;
  return a.index === b.index && a.vendorId === b.vendorId && a.deviceId === b.deviceId && a.name === b.name;
}

/* ===== Pure helpers ===== */

export function cloneMultiGpuSettings(s: MultiGpuSettings): MultiGpuSettings {
  return {
    version: s.version,
    enabled: s.enabled,
    disabledDevices: s.disabledDevices.map(cloneDeviceRef),
    primaryDevice: s.primaryDevice ? cloneDeviceRef(s.primaryDevice) : null,
    includeIntegrated: s.includeIntegrated,
    maxDevices: s.maxDevices,
    schedule: {
      sampleSeconds: s.schedule.sampleSeconds,
      primaryChunkSeconds: s.schedule.primaryChunkSeconds,
      auxChunkSeconds: s.schedule.auxChunkSeconds,
    },
    keyframeIntervalSeconds: s.keyframeIntervalSeconds,
    preflightTimeoutSeconds: s.preflightTimeoutSeconds,
    workerProfile: s.workerProfile,
  };
}

/**
 * Lenient normalizer that never throws and is idempotent. Mirrors Rust
 * `MultiGpuSettings::sanitized()` so the UI never sends a shape Rust would reject;
 * it uses the hard clamps (not the UI slider ranges), so a loaded value outside the
 * slider range round-trips untouched until the user moves the slider.
 */
export function sanitizeMultiGpuSettings(input: unknown): MultiGpuSettings {
  const raw: Record<string, unknown> = isRecord(input) ? input : {};
  const rawSchedule: Record<string, unknown> = isRecord(raw.schedule) ? raw.schedule : {};

  const disabledDevices: MultiGpuDeviceRef[] = [];
  const seen = new Set<string>();
  if (Array.isArray(raw.disabledDevices)) {
    for (const entry of raw.disabledDevices) {
      if (disabledDevices.length >= MAX_DISABLED_DEVICE_REFS) break;
      const ref = sanitizeDeviceRef(entry);
      if (!ref) continue;
      const key = `${ref.index}:${ref.vendorId}:${ref.deviceId}`;
      if (seen.has(key)) continue;
      seen.add(key);
      disabledDevices.push(ref);
    }
  }

  const primaryDevice = raw.primaryDevice == null ? null : sanitizeDeviceRef(raw.primaryDevice);

  const rawMax = toFiniteNumber(raw.maxDevices);
  const maxDevices = rawMax === null ? null : clamp(Math.round(rawMax), MULTI_GPU_UI_RANGES.maxDevicesHardMin, MULTI_GPU_UI_RANGES.maxDevicesHardMax);

  const scheduleRanges = MULTI_GPU_UI_RANGES.schedule;
  const sample = toFiniteNumber(rawSchedule.sampleSeconds);
  const primaryChunk = toFiniteNumber(rawSchedule.primaryChunkSeconds);
  const auxChunk = toFiniteNumber(rawSchedule.auxChunkSeconds);
  const keyframe = toFiniteNumber(raw.keyframeIntervalSeconds);
  const preflight = toFiniteNumber(raw.preflightTimeoutSeconds);
  const keyframeRange = MULTI_GPU_UI_RANGES.keyframeIntervalSeconds;
  const preflightRange = MULTI_GPU_UI_RANGES.preflightTimeoutSeconds;

  return {
    version: 1,
    enabled: typeof raw.enabled === 'boolean' ? raw.enabled : true,
    disabledDevices,
    primaryDevice,
    includeIntegrated: typeof raw.includeIntegrated === 'boolean' ? raw.includeIntegrated : true,
    maxDevices,
    schedule: {
      sampleSeconds: sample === null ? scheduleRanges.sampleSeconds.fallback : clamp(sample, scheduleRanges.sampleSeconds.hardMin, scheduleRanges.sampleSeconds.hardMax),
      primaryChunkSeconds:
        primaryChunk === null
          ? scheduleRanges.primaryChunkSeconds.fallback
          : clamp(primaryChunk, scheduleRanges.primaryChunkSeconds.hardMin, scheduleRanges.primaryChunkSeconds.hardMax),
      auxChunkSeconds:
        auxChunk === null ? scheduleRanges.auxChunkSeconds.fallback : clamp(auxChunk, scheduleRanges.auxChunkSeconds.hardMin, scheduleRanges.auxChunkSeconds.hardMax),
    },
    keyframeIntervalSeconds: keyframe === null ? keyframeRange.fallback : clamp(Math.round(keyframe), keyframeRange.hardMin, keyframeRange.hardMax),
    preflightTimeoutSeconds: preflight === null ? preflightRange.fallback : clamp(Math.round(preflight), preflightRange.hardMin, preflightRange.hardMax),
    workerProfile: typeof raw.workerProfile === 'boolean' ? raw.workerProfile : false,
  };
}

/** Structural compare over all 11 fields (used for the no-op guard, `isDefault`, and round-trip checks). */
export function deepEqualMultiGpuSettings(a: MultiGpuSettings, b: MultiGpuSettings): boolean {
  if (a.version !== b.version) return false;
  if (a.enabled !== b.enabled) return false;
  if (a.includeIntegrated !== b.includeIntegrated) return false;
  if (a.maxDevices !== b.maxDevices) return false;
  if (a.keyframeIntervalSeconds !== b.keyframeIntervalSeconds) return false;
  if (a.preflightTimeoutSeconds !== b.preflightTimeoutSeconds) return false;
  if (a.workerProfile !== b.workerProfile) return false;
  if (a.schedule.sampleSeconds !== b.schedule.sampleSeconds) return false;
  if (a.schedule.primaryChunkSeconds !== b.schedule.primaryChunkSeconds) return false;
  if (a.schedule.auxChunkSeconds !== b.schedule.auxChunkSeconds) return false;
  if (a.disabledDevices.length !== b.disabledDevices.length) return false;
  for (let i = 0; i < a.disabledDevices.length; i++) {
    const x = a.disabledDevices[i];
    const y = b.disabledDevices[i];
    if (x.index !== y.index || x.vendorId !== y.vendorId || x.deviceId !== y.deviceId || x.name !== y.name) return false;
  }
  return sameDeviceRef(a.primaryDevice, b.primaryDevice);
}

/* ===== IPC wrappers ===== */

let saveSeq = 0;
let saveChain: Promise<unknown> = Promise.resolve();

/** Not cached. Ordered behind any in-flight save so a remount never reads the pre-save file. */
export function getMultiGpuSettings(): Promise<MultiGpuSettings> {
  return saveChain
    .catch(() => undefined)
    .then(() => invoke<unknown>('get_multi_gpu_settings'))
    .then((raw) => sanitizeMultiGpuSettings(raw));
}

function dispatchChanged(detail: MultiGpuSettings): void {
  if (typeof window !== 'undefined') {
    window.dispatchEvent(new CustomEvent(MULTI_GPU_SETTINGS_CHANGED, { detail }));
  }
}

/**
 * Serialized, latest-wins whole-object save. Returns the sanitized effective settings Rust
 * actually persisted. Every call is written (no supersede skip): the chain already orders
 * writes, and a write must never resolve with an un-persisted payload because callers use
 * the resolution as their "confirmed on disk" value.
 */
export function saveMultiGpuSettings(next: MultiGpuSettings): Promise<MultiGpuSettings> {
  const seq = ++saveSeq;
  const payload = cloneMultiGpuSettings(sanitizeMultiGpuSettings(next));
  const run = saveChain
    .catch(() => undefined)
    .then(async () => {
      const raw = await invoke<unknown>('set_multi_gpu_settings', { settings: payload });
      const eff = isRecord(raw) ? sanitizeMultiGpuSettings(raw) : cloneMultiGpuSettings(payload);
      if (seq === saveSeq) dispatchChanged(cloneMultiGpuSettings(eff));
      return eff;
    });
  saveChain = run.catch(() => undefined); // rejections never block later writes
  return run;
}

/** Reset = write DEFAULTS through the same serialized save path. */
export function resetMultiGpuSettings(): Promise<MultiGpuSettings> {
  return saveMultiGpuSettings(cloneMultiGpuSettings(DEFAULT_MULTI_GPU_SETTINGS));
}

let devicesPending: Promise<VulkanAdapters | null> | null = null;

/**
 * Session-cached adapter probe (negative-cached like `getMsaaSupport`).
 * `force = true` re-probes (Re-scan GPUs). Failures map to `null`, never reject.
 */
export function getVulkanAdapters(force = false): Promise<VulkanAdapters | null> {
  if (force) devicesPending = null;
  if (!devicesPending) {
    devicesPending = invoke<unknown>('get_vulkan_adapters')
      .then((raw) => normalizeVulkanAdapters(raw))
      .catch(() => null);
  }
  return devicesPending;
}

const VULKAN_DEVICE_TYPES: readonly VulkanDeviceType[] = ['other', 'integrated', 'discrete', 'virtual', 'cpu'];

function normalizeDeviceType(raw: unknown): VulkanDeviceType | null {
  return typeof raw === 'string' && (VULKAN_DEVICE_TYPES as readonly string[]).includes(raw) ? (raw as VulkanDeviceType) : null;
}

function normalizeAdapter(raw: unknown): VulkanAdapter | null {
  if (!isRecord(raw)) return null;
  const index = toU32(raw.index);
  if (index === null) return null;
  const rawIntegrated = typeof raw.integrated === 'boolean' ? raw.integrated : null;
  const knownType = normalizeDeviceType(raw.deviceType);
  const deviceType: VulkanDeviceType = knownType ?? (rawIntegrated === true ? 'integrated' : 'other');
  const integrated = rawIntegrated !== null ? rawIntegrated : deviceType === 'integrated';
  const videoQueue = toFiniteNumber(raw.videoEncodeQueueFamily);
  return {
    index,
    name: sanitizeDeviceName(raw.name),
    vendorId: toU32(raw.vendorId) ?? 0,
    deviceId: toU32(raw.deviceId) ?? 0,
    apiVersion: toU32(raw.apiVersion) ?? 0,
    integrated,
    deviceType,
    h264Encode: raw.h264Encode === true,
    hevcEncode: raw.hevcEncode === true,
    av1Encode: raw.av1Encode === true,
    sampleCounts: Array.isArray(raw.sampleCounts) ? raw.sampleCounts.filter((n): n is number => typeof n === 'number' && Number.isFinite(n)) : [],
    videoEncodeQueueFamily: videoQueue === null ? null : Math.trunc(videoQueue),
  };
}

/** Accepts `{ adapters, selected }`, `{ devices, selected }` or a bare adapter array; throws on anything else. */
export function normalizeVulkanAdapters(raw: unknown): VulkanAdapters {
  let list: unknown[];
  if (Array.isArray(raw)) list = raw;
  else if (isRecord(raw) && Array.isArray(raw.adapters)) list = raw.adapters;
  else if (isRecord(raw) && Array.isArray(raw.devices)) list = raw.devices;
  else throw new TypeError('get_vulkan_adapters returned an unexpected payload');
  const adapters: VulkanAdapter[] = [];
  for (const entry of list) {
    const adapter = normalizeAdapter(entry);
    if (adapter) adapters.push(adapter);
  }
  const selected = isRecord(raw) && typeof raw.selected === 'number' && Number.isFinite(raw.selected) ? raw.selected : null;
  return { adapters, selected };
}

/* ===== Device-policy selectors (preview only; Rust `prepare.rs` is authoritative) ===== */

export function deviceRefOf(a: VulkanAdapter): MultiGpuDeviceRef {
  return { index: a.index, vendorId: a.vendorId, deviceId: a.deviceId, name: sanitizeDeviceName(a.name) };
}

/** Rust `DeviceRef::matches(sel, d, all)`: vendor+device equal AND (index equal OR `all` has exactly one such device). */
export function matchesAdapter(ref: MultiGpuDeviceRef, a: VulkanAdapter, all: readonly VulkanAdapter[]): boolean {
  if (a.vendorId !== ref.vendorId || a.deviceId !== ref.deviceId) return false;
  if (a.index === ref.index) return true;
  let n = 0;
  for (const o of all) {
    if (o.vendorId === ref.vendorId && o.deviceId === ref.deviceId) {
      n += 1;
      if (n > 1) return false;
    }
  }
  return n === 1;
}

export function isAdapterSelectable(a: VulkanAdapter): boolean {
  return a.h264Encode || a.hevcEncode;
}

export function isAdapterExcluded(settings: MultiGpuSettings, a: VulkanAdapter): boolean {
  return a.integrated && !settings.includeIntegrated;
}

export function isDeviceDisabled(settings: MultiGpuSettings, a: VulkanAdapter, all: readonly VulkanAdapter[]): boolean {
  return settings.disabledDevices.some((r) => matchesAdapter(r, a, all));
}

export function isAdapterParticipating(settings: MultiGpuSettings, a: VulkanAdapter, all: readonly VulkanAdapter[]): boolean {
  return isAdapterSelectable(a) && !isAdapterExcluded(settings, a) && !isDeviceDisabled(settings, a, all);
}

/** Mirrors `prepare.rs` policy steps: codec filter -> exclusions -> integrated policy -> dedupe by index. */
export function eligibleForCodec(settings: MultiGpuSettings, adapters: readonly VulkanAdapter[], codec: MultiGpuCodec): VulkanAdapter[] {
  const flag = codec === 'hevc' ? 'hevcEncode' : 'h264Encode';
  const capable = adapters.filter((a) => a[flag]);
  // Policy filter; `capable` stays the uniqueness universe for matches().
  let list = capable.filter((a) => !settings.disabledDevices.some((r) => matchesAdapter(r, a, capable)));
  if (!settings.includeIntegrated) list = list.filter((a) => !a.integrated);
  // Dedupe by index (first wins).
  const seen = new Set<number>();
  return list.filter((a) => {
    if (seen.has(a.index)) return false;
    seen.add(a.index);
    return true;
  });
}

/** Exact backend order of `selected[]` for a codec: primary election, discrete-first rest, then the cap. */
export function effectiveAdapterOrder(settings: MultiGpuSettings, adapters: readonly VulkanAdapter[], codec: MultiGpuCodec): VulkanAdapter[] {
  const eligible = eligibleForCodec(settings, adapters, codec);
  if (eligible.length === 0) return [];
  // Primary election: explicit match against the filtered list, else first non-integrated, else first.
  let primaryAt = -1;
  const pinned = settings.primaryDevice;
  if (pinned) {
    primaryAt = eligible.findIndex((a) => matchesAdapter(pinned, a, eligible));
  }
  if (primaryAt < 0) {
    primaryAt = eligible.findIndex((a) => !a.integrated);
    if (primaryAt < 0) primaryAt = 0;
  }
  const primary = eligible[primaryAt];
  const rest = eligible.filter((_, i) => i !== primaryAt);
  rest.sort((x, y) => Number(x.integrated) - Number(y.integrated)); // stable: discrete first, enumeration order within a kind
  const selected = [primary, ...rest];
  const cap = settings.maxDevices === null ? selected.length : Math.max(2, Math.trunc(settings.maxDevices));
  return selected.slice(0, cap);
}

/** Primary adapter for a codec only when multi-GPU can engage for that codec (order length >= 2). */
export function codecPrimary(settings: MultiGpuSettings, adapters: readonly VulkanAdapter[], codec: MultiGpuCodec): VulkanAdapter | null {
  const order = effectiveAdapterOrder(settings, adapters, codec);
  return order.length >= 2 ? order[0] : null;
}

/**
 * Participating adapter that no usable codec's capped order includes (3 GPUs + maxDevices 2 -> 3rd is capped out).
 * With `maxDevices: null` (Auto) nothing can be capped out; adapters excluded only by codec coverage get no note.
 */
export function isCappedOut(settings: MultiGpuSettings, adapters: readonly VulkanAdapter[], a: VulkanAdapter): boolean {
  if (settings.maxDevices === null) return false;
  let considered = false;
  for (const codec of ['h264', 'hevc'] as const) {
    const eligible = eligibleForCodec(settings, adapters, codec);
    if (eligible.length < 2) continue;
    if (!eligible.some((x) => x.index === a.index)) continue; // not this codec's adapter (incapable / excluded / disabled)
    considered = true;
    if (effectiveAdapterOrder(settings, adapters, codec).some((x) => x.index === a.index)) return false;
  }
  return considered;
}

/** First enabled (participating) non-integrated adapter, else first participating adapter; display-only. */
export function predictedPrimary(settings: MultiGpuSettings, adapters: readonly VulkanAdapter[]): VulkanAdapter | null {
  const enabled = adapters.filter((a) => isAdapterParticipating(settings, a, adapters));
  return enabled.find((a) => !a.integrated) ?? enabled[0] ?? null;
}
