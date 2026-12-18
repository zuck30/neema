import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { WebLinksAddon } from '@xterm/addon-web-links';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { getCurrentWindow } from '@tauri-apps/api/window';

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

let term = null;
let fitAddon = null;
let containerObserver = null;
let fitFrame = null;
let fitTimer = null;
let lastCols = 0;
let lastRows = 0;
let lastAlternate = null;
let handlers = null;
let pendingAppearance = null;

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

function checkAlternate() {
  if (!term || !handlers) return;
  const alternate = term.buffer.active.type === 'alternate';
  if (alternate !== lastAlternate) {
    lastAlternate = alternate;
    handlers.onAlternate(alternate);
  }
}

function scheduleFit() {
  if (fitFrame !== null) return;
  fitFrame = requestAnimationFrame(() => {
    fitFrame = null;
    if (!term || !fitAddon) return;
    try {
      fitAddon.fit();
    } catch {
      return;
    }
    if (term.cols !== lastCols || term.rows !== lastRows) {
      lastCols = term.cols;
      lastRows = term.rows;
      if (handlers) handlers.onResize(term.cols, term.rows);
    }
  });
}

function mountTerminal(container, onData, onResize, onAlternate) {
  if (term || !container) return false;
  handlers = { onData, onResize, onAlternate };
  const appearance = pendingAppearance || {};
  term = new Terminal({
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
  fitAddon = new FitAddon();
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

  term.onData((data) => {
    if (!handlers) return;
    const bytes = new TextEncoder().encode(data);
    handlers.onData(bytesToBase64(bytes));
  });

  const sendKeySequence = (sequence, event) => {
    event.preventDefault();
    if (typeof term.input === 'function') {
      term.input(sequence, true);
    } else if (handlers) {
      const bytes = new TextEncoder().encode(sequence);
      handlers.onData(bytesToBase64(bytes));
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
    term.buffer.onBufferChange(() => checkAlternate());
  }

  containerObserver = new ResizeObserver(() => scheduleFit());
  containerObserver.observe(container);

  // Fit synchronously once so the shell starts even when rAF is throttled
  // (for example while the window is occluded).
  try {
    fitAddon.fit();
  } catch {
    // The observer will retry once the container has real dimensions.
  }
  lastCols = term.cols;
  lastRows = term.rows;
  if (handlers) handlers.onResize(term.cols, term.rows);
  scheduleFit();
  return true;
}

function writeBase64(data) {
  if (!term) return;
  term.write(base64ToBytes(data), () => checkAlternate());
}

function clearTerminal() {
  if (term) term.clear();
}

function resetTerminal() {
  if (!term) return;
  term.reset();
  checkAlternate();
  scheduleFit();
}

function focusTerminal() {
  if (term) term.focus();
}

function pasteText(text) {
  if (term && typeof text === 'string') term.paste(text);
}

function closeWindow() {
  getCurrentWindow()
    .close()
    .catch(() => {});
}

function assetUrl(path) {
  return convertFileSrc(path, 'neema-asset');
}

function terminalSize() {
  return term ? [term.cols, term.rows] : [80, 24];
}

function isAlternate() {
  if (!term) return false;
  return term.buffer.active.type === 'alternate';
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
  if (!term) return;
  term.options.theme = pendingAppearance.theme;
  term.options.fontFamily = pendingAppearance.fontFamily;
  term.options.fontSize = pendingAppearance.fontSize;
  term.options.lineHeight = pendingAppearance.lineHeight;
  scheduleTerminalFit();
}

function scheduleTerminalFit() {
  if (fitTimer !== null) clearTimeout(fitTimer);
  fitTimer = setTimeout(() => {
    fitTimer = null;
    scheduleFit();
  }, 100);
}

function blurTerminal() {
  if (term && typeof term.blur === 'function') term.blur();
}

function setTerminalInputEnabled(enabled) {
  if (term) term.options.disableStdin = !enabled;
}

window.__neema = {
  invoke: (command, args) => invoke(command, args ?? {}),
  listen: (event, handler) => listen(event, (received) => handler(received.payload)),
  mountTerminal,
  writeBase64,
  clearTerminal,
  resetTerminal,
  focusTerminal,
  pasteText,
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
};
