import { execSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const cargoBin = path.join(os.homedir(), '.cargo', 'bin');
const env = {
  ...process.env,
  PATH: `${cargoBin}:${process.env.PATH || ''}`,
};

function hasCommand(cmd) {
  const res = spawnSync('which', [cmd], { env, stdio: 'ignore' });
  return res.status === 0;
}

function run(cmd, options = {}) {
  execSync(cmd, { stdio: 'inherit', env, ...options });
}

function ensureRustToolchain() {
  if (!hasCommand('cargo') || !hasCommand('rustc')) {
    console.log('[INFO] Installing Rust toolchain (stable + wasm32-unknown-unknown)...');
    run(
      'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable --target wasm32-unknown-unknown'
    );
  } else {
    const targets = execSync('rustup target list --installed', { env, encoding: 'utf8' });
    if (!targets.includes('wasm32-unknown-unknown')) {
      console.log('[INFO] Adding wasm32-unknown-unknown target...');
      run('rustup target add wasm32-unknown-unknown');
    }
  }
}

async function ensureTrunk() {
  if (hasCommand('trunk')) {
    return;
  }
  fs.mkdirSync(cargoBin, { recursive: true });
  console.log('[INFO] Downloading prebuilt Trunk binary...');
  const resp = await fetch('https://api.github.com/repos/trunk-rs/trunk/releases/latest', {
    headers: { 'User-Agent': 'cham-cong-ca-nhan-builder' },
  });
  if (!resp.ok) {
    throw new Error(`Failed to fetch Trunk release metadata: HTTP ${resp.status}`);
  }
  const release = await resp.json();
  const assets = Array.isArray(release.assets) ? release.assets : [];
  const asset =
    assets.find((a) => a.name && a.name.includes('x86_64-unknown-linux-musl.tar.gz')) ||
    assets.find((a) => a.name && a.name.includes('x86_64-unknown-linux-gnu.tar.gz'));

  if (!asset || !asset.browser_download_url) {
    throw new Error('Could not find Linux x86_64 Trunk binary in latest GitHub release');
  }

  run(`curl -sL "${asset.browser_download_url}" | tar -xz -C "${cargoBin}"`);
}

async function main() {
  const mode = process.argv[2] || 'build';

  if (mode === 'lint') {
    ensureRustToolchain();
    run('cargo check --target wasm32-unknown-unknown');
    return;
  }

  ensureRustToolchain();
  await ensureTrunk();
  console.log('[INFO] Building Leptos WebAssembly bundle via Trunk...');
  run('trunk build --release');
  console.log('[INFO] Rust WASM build complete.');
}

main().catch((err) => {
  console.error('[ERROR]', err?.message || err);
  process.exit(1);
});
