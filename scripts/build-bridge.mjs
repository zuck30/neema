import { copyFile, mkdir } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const outDir = resolve(root, 'crates/ui/static');

await mkdir(outDir, { recursive: true });

await build({
  entryPoints: [resolve(root, 'crates/ui/src/bridge/xterm_bridge.js')],
  bundle: true,
  format: 'iife',
  platform: 'browser',
  target: ['es2022'],
  minify: true,
  legalComments: 'none',
  outfile: resolve(outDir, 'xterm_bridge.js'),
});

await copyFile(
  resolve(root, 'node_modules/@xterm/xterm/css/xterm.css'),
  resolve(outDir, 'xterm.css'),
);
await copyFile(resolve(root, 'icons/app-icon.png'), resolve(outDir, 'app-icon.png'));
await copyFile(resolve(root, 'icons/folder_dark.png'), resolve(outDir, 'folder_dark.png'));

const flaticons = [
  'delete',
  'retry',
  'up-arrow',
  'view',
  'unview',
  'explorer',
  'terminal',
  'git',
  'new-file',
  'new-folder',
  'preferences',
  'search',
  'apply',
  'agent-cli',
  'appearance',
  'layout',
  'regions',
  'profile',
  'shortcut',
  'advanced',
];
for (const name of flaticons) {
  await copyFile(
    resolve(root, 'crates/ui/flaticons', `${name}.png`),
    resolve(outDir, `flaticon-${name}.png`),
  );
}
