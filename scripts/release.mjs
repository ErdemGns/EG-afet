// Son kullanıcı yükleyicisini derler: önce eski sürümlerin yükleyicilerini ve paket çıktılarını
// temizler, sonra `tauri build` çalıştırır ve yalnızca yeni yükleyiciyi `release/` klasörüne koyar.
// Kullanım: npm run release
import { execSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const version = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).version;
const releaseDir = join(root, 'release');
const bundleDir = join(root, 'src-tauri', 'target', 'release', 'bundle');

function clean(dir, label) {
  if (!existsSync(dir)) return;
  for (const name of readdirSync(dir)) {
    rmSync(join(dir, name), { recursive: true, force: true });
    console.log(`  silindi (${label}): ${name}`);
  }
}

console.log(`EG AFET ${version} yükleyicisi hazırlanıyor`);
console.log('1) Eski sürümler temizleniyor…');
clean(releaseDir, 'release');
clean(bundleDir, 'bundle');

console.log('2) Derleniyor (npx tauri build)…');
execSync('npx tauri build', { cwd: root, stdio: 'inherit' });

console.log('3) Yükleyiciler release/ klasörüne kopyalanıyor…');
mkdirSync(releaseDir, { recursive: true });
const outputs = [];
for (const sub of ['nsis', 'msi', 'dmg', 'appimage', 'deb']) {
  const d = join(bundleDir, sub);
  if (!existsSync(d)) continue;
  for (const name of readdirSync(d)) {
    const p = join(d, name);
    if (!statSync(p).isFile() || !/\.(exe|msi|dmg|AppImage|deb)$/.test(name)) continue;
    copyFileSync(p, join(releaseDir, name));
    const sha = createHash('sha256').update(readFileSync(p)).digest('hex');
    outputs.push(`${name}  ${(statSync(p).size / 1048576).toFixed(1)} MB  SHA-256 ${sha}`);
  }
}
if (!outputs.length) {
  console.error('Yükleyici bulunamadı.');
  process.exit(1);
}
for (const o of outputs) console.log('  ' + o);
