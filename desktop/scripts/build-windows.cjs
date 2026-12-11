const { spawnSync } = require('node:child_process');
const { realpathSync } = require('node:fs');
const { resolve } = require('node:path');

const desktop = resolve(__dirname, '..');
const locations = [
  [resolve(desktop, '..'), '/flowdesk-source'],
  [process.env.USERPROFILE, '/windows-user'],
  [process.env.TMP, '/temporary'],
  [process.env.TEMP, '/temporary'],
  [process.env.CARGO_HOME, '/cargo'],
  [process.env.RUSTUP_HOME, '/rust'],
  [process.env.CARGO_TARGET_DIR, '/flowdesk-build'],
].filter(([path]) => path);

const prefixes = new Map();
for (const [path, replacement] of locations) {
  const absolute = resolve(path);
  prefixes.set(absolute, replacement);
  prefixes.set(absolute.replaceAll('\\', '/'), replacement);
  try {
    prefixes.set(realpathSync(absolute), replacement);
  } catch (_) {
    // Cargo may create the target directory at the start of this build.
  }
}
const remaps = Array.from(prefixes).sort((a, b) => a[0].length - b[0].length)
  .map(([path, replacement]) => '--remap-path-prefix=' + path + '=' + replacement);
const separator = String.fromCharCode(31);
const suppliedFlags = (process.env.CARGO_ENCODED_RUSTFLAGS || '').split(separator).filter(Boolean);
const env = {
  ...process.env,
  CARGO_ENCODED_RUSTFLAGS: suppliedFlags.concat(remaps).join(separator),
};
const cli = resolve(desktop, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
const result = spawnSync(process.execPath, [
  cli, 'build', '--target', 'x86_64-pc-windows-msvc', '--bundles', 'nsis', '--ci',
], { cwd: desktop, env, stdio: 'inherit' });
if (result.error) throw result.error;
process.exitCode = result.status ?? 1;
