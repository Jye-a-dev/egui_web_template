import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
export const ROOT_DIR = path.resolve(__dirname, '..');

/**
 * Parse file `.env` đơn giản; `process.env` luôn có độ ưu tiên cao hơn `.env`.
 */
export function loadEnv() {
  const envFile = path.join(ROOT_DIR, '.env');
  const fileEnv = {};

  if (fs.existsSync(envFile)) {
    const content = fs.readFileSync(envFile, 'utf8');
    for (const rawLine of content.split(/\r?\n/)) {
      const line = rawLine.trim();
      if (!line || line.startsWith('#')) {
        continue;
      }
      const eqIndex = line.indexOf('=');
      if (eqIndex === -1) {
        continue;
      }
      const key = line.slice(0, eqIndex).trim();
      let value = line.slice(eqIndex + 1).trim();
      if (
        (value.startsWith('"') && value.endsWith('"')) ||
        (value.startsWith("'") && value.endsWith("'"))
      ) {
        value = value.slice(1, -1);
      }
      if (key) {
        fileEnv[key] = value;
      }
    }
  }

  const mergedEnv = { ...fileEnv, ...process.env };
  const rawPort = process.env.PORT ?? fileEnv.PORT ?? '5000';
  const port = Number.parseInt(rawPort, 10);

  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    throw new Error(`Giá trị PORT không hợp lệ: "${rawPort}"`);
  }

  mergedEnv.PORT = String(port);
  return { env: mergedEnv, port };
}
