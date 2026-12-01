import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { ROOT_DIR, loadEnv } from './env.mjs';

const { env, port } = loadEnv();
const isWindows = process.platform === 'win32';
const npxBin = isWindows ? 'npx.cmd' : 'npx';
const assetsDir = path.join(ROOT_DIR, 'assets');

fs.mkdirSync(assetsDir, { recursive: true });

const twArgs = [
  '@tailwindcss/cli',
  '-i',
  'src/styles/global.css',
  '-o',
  'assets/app.css',
];

const initialCss = spawnSync(npxBin, twArgs, {
  cwd: ROOT_DIR,
  env,
  stdio: 'inherit',
  shell: isWindows,
});

if (initialCss.status !== 0) {
  process.exit(initialCss.status ?? 1);
}

const cssWatcher = spawn(npxBin, [...twArgs, '--watch'], {
  cwd: ROOT_DIR,
  env,
  stdio: 'inherit',
  shell: isWindows,
});

const trunkServer = spawn(
  'trunk',
  ['serve', '--address', '0.0.0.0', '--port', String(port)],
  {
    cwd: ROOT_DIR,
    env,
    stdio: 'inherit',
  },
);

const shutdown = (code = 0) => {
  cssWatcher.kill();
  trunkServer.kill();
  process.exit(code);
};

process.on('SIGINT', () => shutdown(0));
process.on('SIGTERM', () => shutdown(0));

trunkServer.on('exit', (code) => {
  cssWatcher.kill();
  process.exit(code ?? 0);
});
