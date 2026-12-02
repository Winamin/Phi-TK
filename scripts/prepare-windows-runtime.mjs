// Tauri's beforeBundleCommand: stage the actual PE dependency closure beside
// the installed executable. No hard-coded MinGW installation or DLL versions.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const tauri = path.join(root, 'src-tauri');
const output = path.join(tauri, 'runtime-dlls');

export function peImports(file) {
  const data = fs.readFileSync(file);
  const checked = (offset, size) => {
    if (offset < 0 || offset + size > data.length) throw new Error(`Invalid PE file: ${file}`);
    return offset;
  };
  const u16 = offset => data.readUInt16LE(checked(offset, 2));
  const u32 = offset => data.readUInt32LE(checked(offset, 4));
  if (u16(0) !== 0x5a4d) throw new Error(`Not a PE file: ${file}`);
  const header = u32(0x3c);
  if (u32(header) !== 0x4550) throw new Error(`Not a PE file: ${file}`);
  const optional = header + 24;
  const magic = u16(optional);
  if (magic !== 0x10b && magic !== 0x20b) throw new Error(`Unknown PE format: ${file}`);
  const directory = optional + (magic === 0x20b ? 112 : 96);
  const directoryCount = u32(directory - 4);
  const sections = header + 24 + u16(header + 20);
  const offsetOf = rva => {
    if (rva < u32(optional + 60)) return checked(rva, 1);
    for (let i = 0; i < u16(header + 6); i++) {
      const section = sections + i * 40;
      const address = u32(section + 12);
      if (rva >= address && rva < address + Math.max(u32(section + 8), u32(section + 16))) {
        return checked(u32(section + 20) + rva - address, 1);
      }
    }
    throw new Error(`Invalid PE RVA in ${file}: ${rva}`);
  };
  const stringAt = rva => {
    const start = offsetOf(rva);
    const end = data.indexOf(0, start);
    if (end < 0) throw new Error(`Unterminated PE import in ${file}`);
    return data.toString('ascii', start, end);
  };
  const imports = new Set();
  const importRva = directoryCount > 1 ? u32(directory + 8) : 0;
  if (importRva) {
    for (let offset = offsetOf(importRva); u32(offset + 12); offset += 20) {
      imports.add(stringAt(u32(offset + 12)));
    }
  }
  // Delay-loaded imports are dependencies too. RVA-based descriptors are the
  // standard format used by current MSVC and MinGW linkers.
  const delayRva = directoryCount > 13 ? u32(directory + 13 * 8) : 0;
  if (delayRva) {
    for (let offset = offsetOf(delayRva); u32(offset + 4); offset += 32) {
      if (!(u32(offset) & 1)) throw new Error(`Unsupported VA-based delay imports in ${file}`);
      imports.add(stringAt(u32(offset + 4)));
    }
  }
  return { machine: u16(header + 4), imports: [...imports] };
}

function findFile(directory, name) {
  if (!fs.existsSync(directory)) return null;
  const entry = fs.readdirSync(directory).find(file => file.toLowerCase() === name.toLowerCase());
  return entry ? path.join(directory, entry) : null;
}

function rustcSysrootBin() {
  try {
    const sysroot = execFileSync('rustc', ['--print', 'sysroot'], { encoding: 'utf8', windowsHide: true }).trim();
    return path.join(sysroot, 'bin');
  } catch {
    return null;
  }
}

function executablePath() {
  if (process.env.PHITK_BUNDLE_EXE) return path.resolve(process.env.PHITK_BUNDLE_EXE);
  let metadata;
  try {
    metadata = JSON.parse(execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1',
      '--manifest-path', path.join(tauri, 'Cargo.toml')], { encoding: 'utf8', windowsHide: true }));
  } catch (error) {
    throw new Error(`Unable to locate Cargo target directory: ${error.message}`);
  }
  const target = process.env.TAURI_ENV_TARGET_TRIPLE;
  const profile = process.env.TAURI_ENV_DEBUG === 'true' ? 'debug' : 'release';
  const candidates = [
    target && path.join(metadata.target_directory, target, profile, 'Phi-TK.exe'),
    path.join(metadata.target_directory, profile, 'Phi-TK.exe'),
  ].filter(Boolean).filter(file => fs.existsSync(file));
  if (!candidates.length) throw new Error('Phi-TK.exe was not found; run this hook after Cargo builds the app.');
  return candidates[0];
}

export function stageRuntime(exe, destination, extraDirectories = []) {
  const systemRoot = process.env.SystemRoot || 'C:\\Windows';
  const system = [path.join(systemRoot, 'System32'), path.join(systemRoot, 'SysWOW64')];
  const search = [path.dirname(exe), tauri, rustcSysrootBin(), ...extraDirectories,
    ...(process.env.PHITK_RUNTIME_DLL_DIRS || '').split(path.delimiter),
    ...(process.env.PATH || '').split(path.delimiter)].filter(Boolean);
  const machine = peImports(exe).machine;
  const queue = [exe];
  const files = new Map();
  const visited = new Set();
  while (queue.length) {
    const current = queue.shift();
    if (visited.has(current.toLowerCase())) continue;
    visited.add(current.toLowerCase());
    const { imports } = peImports(current);
    for (const name of imports) {
      const key = name.toLowerCase();
      if (key.startsWith('api-ms-win-') || key.startsWith('ext-ms-win-')) continue;
      // Microsoft redistributables are app-local dependencies, even when the
      // developer machine happens to have copies in System32.
      const redistributable = /^(vcruntime|msvcp|concrt|vcomp|vcamp|mfc|atl)\d|^ucrtbase\.dll$/i.test(name);
      if (!redistributable && system.some(directory => findFile(directory, name))) continue;
      if (files.has(key)) continue;
      let resolved;
      for (const directory of [path.dirname(current), ...search]) {
        const candidate = findFile(directory, name);
        if (candidate && peImports(candidate).machine === machine) { resolved = candidate; break; }
      }
      if (!resolved) {
        throw new Error(`Missing runtime DLL ${name}, imported by ${path.basename(current)}. Add its matching-architecture directory to PHITK_RUNTIME_DLL_DIRS or PATH.`);
      }
      files.set(key, resolved);
      queue.push(resolved);
    }
  }
  fs.mkdirSync(destination, { recursive: true });
  // This directory contains generated bundle payload only; stale DLLs must not
  // survive a toolchain switch. Keep the tracked placeholder.
  for (const name of fs.readdirSync(destination)) {
    if (/\.dll$/i.test(name)) fs.unlinkSync(path.join(destination, name));
  }
  for (const [name, source] of files) {
    fs.copyFileSync(source, path.join(destination, name));
  }
  return [...files.keys()];
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const targetPlatform = process.env.TAURI_ENV_PLATFORM || process.platform;
  if (targetPlatform === 'windows' || targetPlatform === 'win32') {
    const exe = executablePath();
    const files = stageRuntime(exe, output);
    // The existing resource entry also supplies WebView2Loader during tauri
    // dev on a fresh checkout. Avoid two bundle entries for the same filename.
    if (files.includes('webview2loader.dll')) {
      const loader = path.join(tauri, 'WebView2Loader.dll');
      if (peImports(loader).machine !== peImports(exe).machine) {
        throw new Error('src-tauri/WebView2Loader.dll does not match the target architecture.');
      }
      fs.unlinkSync(path.join(output, 'webview2loader.dll'));
    }
    console.log(`Bundling ${files.length} runtime DLLs: ${files.join(', ')}`);
  }
}
