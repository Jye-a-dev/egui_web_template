import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { ROOT_DIR, loadEnv } from './env.mjs';

const { env } = loadEnv();
const isWindows = process.platform === 'win32';
const npxBin = isWindows ? 'npx.cmd' : 'npx';

fs.mkdirSync(path.join(ROOT_DIR, 'assets'), { recursive: true });

const cssBuild = spawnSync(
  npxBin,
  [
    '@tailwindcss/cli',
    '-i',
    'src/styles/global.css',
    '-o',
    'assets/app.css',
    '--minify',
  ],
  {
    cwd: ROOT_DIR,
    env,
    stdio: 'inherit',
    shell: isWindows,
  },
);

if (cssBuild.status !== 0) {
  process.exit(cssBuild.status ?? 1);
}

const trunkBuild = spawnSync('trunk', ['build', '--release'], {
  cwd: ROOT_DIR,
  env,
  stdio: 'inherit',
});

process.exit(trunkBuild.status ?? 0);
