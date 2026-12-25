import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { WebLinksAddon } from '@xterm/addon-web-links';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';

const NEEMA_THEME = {
  background: '#000000',
  foreground: '#d4d4d4',
  cursor: '#facc15',
  cursorAccent: '#000000',
  selectionBackground: '#264f78',
  selectionForeground: '#ffffff',
  black: '#000000',
  red: '#cd3131',
  green: '#0dbc79',
  yellow: '#e5e510',
  blue: '#2472c8',
  magenta: '#bc3fbc',
  cyan: '#11a8cd',
  white: '#e5e5e5',
  brightBlack: '#666666',
  brightRed: '#f14c4c',
  brightGreen: '#23d18b',
  brightYellow: '#f5f543',
  brightBlue: '#3b8eea',
  brightMagenta: '#d670d6',
  brightCyan: '#29b8db',
  brightWhite: '#e5e5e5',
};

const MONO_FONT =
  '"SFMono-Regular", "SF Mono", "JetBrains Mono", Menlo, Monaco, Consolas, monospace';

// Every terminal split owns one entry, keyed by the pane key from the Rust side.
const terminals = new Map();
let pendingAppearance = null;
let fitTimer = null;

const ZOOM_STORAGE_KEY = 'neema.zoom.v1';
const MIN_ZOOM = 0.5;
const MAX_ZOOM = 2.0;
const ZOOM_STEP = 0.1;
let zoomLevel = loadStoredZoom();
let zoomQueue = Promise.resolve();

function clampZoom(value) {
  if (!Number.isFinite(value)) return 1;
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, Math.round(value * 100) / 100));
}

function loadStoredZoom() {
  try {
    const stored = Number(localStorage.getItem(ZOOM_STORAGE_KEY));
    if (Number.isFinite(stored) && stored > 0) return clampZoom(stored);
  } catch {
    // Storage can be unavailable in restricted contexts.
  }
  return 1;
}

function applyZoom(scale) {
  zoomLevel = clampZoom(scale);
  try {
    localStorage.setItem(ZOOM_STORAGE_KEY, String(zoomLevel));
  } catch {
    // Zoom still applies for this session.
  }
  const target = zoomLevel;
  zoomQueue = zoomQueue
    .then(() => getCurrentWebview().setZoom(target))
    .catch(() => {});
  return zoomLevel;
}

function zoomIn() {
  return applyZoom(zoomLevel + ZOOM_STEP);
}

function zoomOut() {
  return applyZoom(zoomLevel - ZOOM_STEP);
}

function zoomReset() {
  return applyZoom(1);
}

if (zoomLevel !== 1) {
  applyZoom(zoomLevel);
}

function bytesToBase64(bytes) {
  let binary = '';
  const chunkSize = 0x8000;
  for (let index = 0; index < bytes.length; index += chunkSize) {
    binary += String.fromCharCode.apply(null, bytes.subarray(index, index + chunkSize));
  }
  return btoa(binary);
}

function base64ToBytes(text) {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  return bytes;
}

function scheduleFit(entry) {
  if (entry.fitFrame !== null) return;
  entry.fitFrame = requestAnimationFrame(() => {
    entry.fitFrame = null;
    if (!entry.term || !entry.fitAddon) return;
    try {
      entry.fitAddon.fit();
    } catch {
      return;
    }
    if (entry.term.cols !== entry.lastCols || entry.term.rows !== entry.lastRows) {
      entry.lastCols = entry.term.cols;
      entry.lastRows = entry.term.rows;
      entry.handlers.onResize(entry.term.cols, entry.term.rows);
    }
  });
}

function scheduleAllFits() {
  for (const entry of terminals.values()) scheduleFit(entry);
}

function checkAlternate(entry) {
  const alternate = entry.term.buffer.active.type === 'alternate';
  if (alternate !== entry.lastAlternate) {
    entry.lastAlternate = alternate;
    entry.handlers.onAlternate(alternate);
  }
}

function mountTerminal(key, container, onData, onResize, onAlternate) {
  if (terminals.has(key) || !container) return false;
  const appearance = pendingAppearance || {};
  const term = new Terminal({
    theme: appearance.theme || NEEMA_THEME,
    fontFamily: appearance.fontFamily || MONO_FONT,
    fontSize: appearance.fontSize || 13,
    lineHeight: appearance.lineHeight || 1.35,
    letterSpacing: 0,
    cursorBlink: true,
    cursorStyle: 'bar',
    scrollback: 10000,
    allowTransparency: false,
    rightClickSelectsWord: true,
    macOptionIsMeta: false,
  });
  const fitAddon = new FitAddon();
  term.loadAddon(fitAddon);
  term.loadAddon(
    new WebLinksAddon((_event, uri) => {
      try {
        window.open(uri, '_blank', 'noopener,noreferrer');
      } catch {
        // External links stay best-effort.
      }
    }),
  );
  term.open(container);

  const entry = {
    key,
    term,
    fitAddon,
    container,
    observer: null,
    fitFrame: null,
    lastCols: 0,
    lastRows: 0,
    lastAlternate: null,
    handlers: { onData, onResize, onAlternate },
  };
  terminals.set(key, entry);

  term.onData((data) => {
    const bytes = new TextEncoder().encode(data);
    entry.handlers.onData(bytesToBase64(bytes));
  });

  const sendKeySequence = (sequence, event) => {
    event.preventDefault();
    if (typeof term.input === 'function') {
      term.input(sequence, true);
    } else {
      const bytes = new TextEncoder().encode(sequence);
      entry.handlers.onData(bytesToBase64(bytes));
    }
    return false;
  };

  term.attachCustomKeyEventHandler((event) => {
    if (event.type !== 'keydown') return true;
    const key = event.key;
    const lower = key.toLowerCase();
    const isBackspace = key === 'Backspace';
    const isDelete = key === 'Delete';
    const isLeft = key === 'ArrowLeft';
    const isRight = key === 'ArrowRight';

    // Let app-level workbench zoom shortcuts bubble instead of sending them
    // to the shell.
    if (
      event.metaKey &&
      !event.ctrlKey &&
      !event.altKey &&
      (key === '=' || key === '+' || key === '-' || key === '_' || key === '0')
    ) {
      return false;
    }

    if (event.metaKey && !event.ctrlKey) {
      if (lower === 'c' && !event.altKey && term.hasSelection()) {
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(term.getSelection()).catch(() => {});
        }
        return false;
      }
      // macOS terminal conventions: cmd-delete kills to the start of the
      // line, cmd-shift/option variants edit by word, cmd-arrows jump to the
      // line boundaries, and cmd-option arrows move by word.
      if (isBackspace) {
        if (event.altKey) return sendKeySequence('\x1b\x7f', event);
        if (event.shiftKey) return sendKeySequence('\x0b', event);
        return sendKeySequence('\x15', event);
      }
      if (isDelete) {
        if (event.altKey) return sendKeySequence('\x1bd', event);
        return sendKeySequence('\x0b', event);
      }
      if (isLeft) {
        if (event.altKey) return sendKeySequence('\x1bb', event);
        return sendKeySequence('\x01', event);
      }
      if (isRight) {
        if (event.altKey) return sendKeySequence('\x1bf', event);
        return sendKeySequence('\x05', event);
      }
    }

    if (event.altKey && !event.ctrlKey && !event.metaKey) {
      if (isBackspace) return sendKeySequence('\x1b\x7f', event);
      if (isDelete) return sendKeySequence('\x1bd', event);
      if (isLeft) return sendKeySequence('\x1bb', event);
      if (isRight) return sendKeySequence('\x1bf', event);
    }
    return true;
  });

  if (term.buffer && term.buffer.onBufferChange) {
    term.buffer.onBufferChange(() => checkAlternate(entry));
  }

  entry.observer = new ResizeObserver(() => scheduleFit(entry));
  entry.observer.observe(container);

  // Fit synchronously once so the shell starts even when rAF is throttled
  // (for example while the window is occluded).
  try {
    fitAddon.fit();
  } catch {
    // The observer will retry once the container has real dimensions.
  }
  entry.lastCols = term.cols;
  entry.lastRows = term.rows;
  entry.handlers.onResize(term.cols, term.rows);
  scheduleFit(entry);
  return true;
}

function attachTerminal(key, container) {
  const entry = terminals.get(key);
  if (!entry || !container) return false;
  if (entry.container !== container) {
    entry.container = container;
    if (entry.term.element) container.appendChild(entry.term.element);
    if (entry.observer) entry.observer.disconnect();
    entry.observer = new ResizeObserver(() => scheduleFit(entry));
    entry.observer.observe(container);
  }
  scheduleFit(entry);
  return true;
}

function writeBase64(key, data) {
  const entry = terminals.get(key);
  if (!entry) return;
  entry.term.write(base64ToBytes(data), () => checkAlternate(entry));
}

function clearTerminal(key) {
  const entry = terminals.get(key);
  if (entry) entry.term.clear();
}

function resetTerminal(key) {
  const entry = terminals.get(key);
  if (!entry) return;
  entry.term.reset();
  checkAlternate(entry);
  scheduleFit(entry);
}

function focusTerminal(key) {
  const entry = terminals.get(key);
  if (entry) entry.term.focus();
}

function disposeTerminal(key) {
  const entry = terminals.get(key);
  if (!entry) return;
  if (entry.fitFrame !== null) cancelAnimationFrame(entry.fitFrame);
  entry.observer.disconnect();
  entry.term.dispose();
  terminals.delete(key);
}

function blurTerminal() {
  for (const entry of terminals.values()) {
    if (typeof entry.term.blur === 'function') entry.term.blur();
  }
}

function setTerminalInputEnabled(enabled) {
  for (const entry of terminals.values()) {
    entry.term.options.disableStdin = !enabled;
  }
}

function closeWindow() {
  getCurrentWindow()
    .close()
    .catch(() => {});
}

function assetUrl(path) {
  return convertFileSrc(path, 'neema-asset');
}

function terminalSize(key) {
  const entry = terminals.get(key);
  return entry ? [entry.term.cols, entry.term.rows] : [80, 24];
}

function isAlternate(key) {
  const entry = terminals.get(key);
  if (!entry) return false;
  return entry.term.buffer.active.type === 'alternate';
}

function applyTerminalTheme(themeJson, fontFamily, fontSize, lineHeight) {
  let theme = NEEMA_THEME;
  try {
    theme = JSON.parse(themeJson);
  } catch {
    theme = NEEMA_THEME;
  }
  pendingAppearance = {
    theme,
    fontFamily: fontFamily || MONO_FONT,
    fontSize: Number(fontSize) || 13,
    lineHeight: Number(lineHeight) || 1.35,
  };
  for (const entry of terminals.values()) {
    entry.term.options.theme = pendingAppearance.theme;
    entry.term.options.fontFamily = pendingAppearance.fontFamily;
    entry.term.options.fontSize = pendingAppearance.fontSize;
    entry.term.options.lineHeight = pendingAppearance.lineHeight;
  }
  scheduleTerminalFit();
}

function scheduleTerminalFit() {
  if (fitTimer !== null) clearTimeout(fitTimer);
  fitTimer = setTimeout(() => {
    fitTimer = null;
    scheduleAllFits();
  }, 100);
}

let pendingUpdate = null;

async function checkForUpdate() {
  try {
    const update = await check({ timeout: 15000 });
    if (!update) {
      pendingUpdate = null;
      return '';
    }
    pendingUpdate = update;
    return update.version;
  } catch (error) {
    console.warn('neema update check failed', error);
    return '';
  }
}

async function installUpdate(onProgress) {
  if (!pendingUpdate) return false;
  let downloaded = 0;
  let contentLength = 0;
  try {
    await pendingUpdate.downloadAndInstall((event) => {
      if (event.event === 'Started') {
        contentLength = event.data.contentLength || 0;
        if (onProgress) onProgress(0, 'Downloading update');
      } else if (event.event === 'Progress') {
        downloaded += event.data.chunkLength || 0;
        const fraction = contentLength > 0 ? Math.min(downloaded / contentLength, 1) : 0;
        if (onProgress) onProgress(fraction, 'Downloading update');
      } else if (event.event === 'Finished') {
        if (onProgress) onProgress(1, 'Installing update');
      }
    });
    pendingUpdate = null;
    return true;
  } catch (error) {
    console.warn('neema update install failed', error);
    return false;
  }
}

async function relaunchApp() {
  await relaunch();
}

window.__neema = {
  invoke: (command, args) => invoke(command, args ?? {}),
  listen: (event, handler) => listen(event, (received) => handler(received.payload)),
  mountTerminal,
  attachTerminal,
  writeBase64,
  clearTerminal,
  resetTerminal,
  focusTerminal,
  disposeTerminal,
  closeWindow,
  assetUrl,
  terminalSize,
  isAlternate,
  applyTerminalTheme,
  scheduleTerminalFit,
  blurTerminal,
  setTerminalInputEnabled,
  zoomIn,
  zoomOut,
  zoomReset,
  checkForUpdate,
  installUpdate,
  relaunchApp,
};
