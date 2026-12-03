import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const output = join(root, 'src-tauri/windows-notices');
const noticeName = 'THIRD-PARTY-NOTICES.txt';
const rustReport = 'RUST-LIBRARY-COPYRIGHT.html';
const readText = (path) => readFileSync(path, 'utf8').replace(/^\uFEFF/, '').replaceAll('\r\n', '\n');
const readJson = (path) => JSON.parse(readText(path));
const fingerprint = (path) => createHash('sha256').update(readText(path)).digest('hex');
const sorted = (items) => [...new Set(items)].sort();

function stylePackages() {
  const css = readText(join(root, 'src/index.css'));
  return sorted([...css.matchAll(/^\s*@import\s+["']((?:@[^/]+\/)?[^./"'][^/"']*)/gm)]
    .map(([, name]) => `node_modules/${name}`));
}

function inputs() {
  return {
    ...Object.fromEntries(['package-lock.json', 'src-tauri/Cargo.lock', 'src-tauri/about.toml', 'src-tauri/windows-notices/upstream-licenses.json']
      .map((path) => [path, fingerprint(join(root, path))])),
    'src/index.css package imports': stylePackages().join(', '),
  };
}

function displayCrate(crate) {
  return `${crate.name} ${crate.version}`;
}

async function rustNotices(report, runtimeTree) {
  const crates = report.crates.map(({ package: crate }) => crate).filter((crate) => crate.source);
  const covered = new Set(crates.map(displayCrate));
  const runtime = readText(runtimeTree).split('\n')
    .map((line) => line.match(/^(\S+) v(\S+)/))
    .filter((match) => match && match[1] !== 'tracelyn')
    .map(([, name, version]) => displayCrate({ name, version }));
  if (!runtime.length) throw new Error('Expected a Windows Cargo runtime dependency tree');
  const missing = runtime.filter((crate) => !covered.has(crate));
  if (!covered.size || missing.length) throw new Error(`Rust notice scan omitted ${sorted(missing).join(', ')}`);

  const sections = report.licenses.filter((license) => license.source_path).flatMap((license) => {
    const names = sorted(license.used_by.map(({ crate }) => crate).filter((crate) => crate.source).map(displayCrate));
    return names.length ? [`${license.id} for ${names.join(', ')}\n\n${license.text.trim()}`] : [];
  });
  const upstream = readJson(join(output, 'upstream-licenses.json'));
  const fallbacks = new Map();
  for (const license of report.licenses.filter((entry) => !entry.source_path)) {
    for (const { crate } of license.used_by.filter(({ crate }) => crate.source)) {
      const { git } = readJson(join(dirname(crate.manifest_path), '.cargo_vcs_info.json'));
      const url = upstream[git.sha1];
      if (!url) throw new Error(`Add the upstream ${license.id} license at ${git.sha1} for ${displayCrate(crate)}`);
      const fallback = fallbacks.get(url) ?? { license: license.id, crates: [] };
      fallback.crates.push(displayCrate(crate));
      fallbacks.set(url, fallback);
    }
  }
  const upstreamNotices = await Promise.all([...fallbacks].map(async ([url, { license, crates }]) => {
    const response = await fetch(url, { signal: AbortSignal.timeout(20_000) });
    if (!response.ok) throw new Error(`Could not retrieve ${url} (${response.status})`);
    const text = (await response.text()).replaceAll('\r\n', '\n').trim();
    if (!text || text.startsWith('<!DOCTYPE html>')) throw new Error(`Expected a license text at ${url}`);
    return `${license} for ${sorted(crates).join(', ')}\n\n${url}\n\n${text}`;
  }));
  sections.push(...upstreamNotices);
  for (const crate of crates) {
    const directory = dirname(crate.manifest_path);
    const supplements = readdirSync(directory, { withFileTypes: true })
      .filter((file) => file.isFile() && /^(notice|copyright|copying)([._-]|$)/i.test(file.name)).map((file) => file.name);
    if (crate.name === 'ring') supplements.push('LICENSE', 'LICENSE-BoringSSL', 'LICENSE-other-bits', 'third_party/fiat/LICENSE');
    for (const file of sorted(supplements)) {
      sections.push(`${displayCrate(crate)} — ${file}\n\n${readText(join(directory, file)).trim()}`);
    }
  }

  const source = crates.filter((crate) => crate.license.includes('MPL-2.0')).map((crate) => {
    const pkg = `${crate.name}-${crate.version}.crate`;
    return `${displayCrate(crate)} — https://static.crates.io/crates/${crate.name}/${pkg}`;
  });
  return { sections: sorted(sections), source: sorted(source), count: crates.length };
}

function frontendNotices(dist, supplements) {
  const lock = readJson(join(root, 'package-lock.json')).packages;
  const assets = join(dist, 'assets');
  const maps = readdirSync(assets).filter((name) => name.endsWith('.js.map'));
  if (!maps.length) throw new Error('Build frontend assets with hidden source maps for the notice scan');
  const shippedCode = maps.flatMap((file) => readJson(join(assets, file)).sources).flatMap((source) => {
    const fromNodeModules = source.replaceAll('\\', '/').match(/(?:^|\/)(node_modules\/.*)/)?.[1];
    return fromNodeModules ? [fromNodeModules.match(/^((?:node_modules\/(?:@[^/]+\/)?[^/]+\/?)+)/)[1].replace(/\/$/, '')] : [];
  });
  if (!shippedCode.length) throw new Error('No bundled npm sources were identified');
  const packages = sorted([...shippedCode, ...stylePackages()]);
  const sections = packages.map((path) => {
    const pkg = readJson(join(root, path, 'package.json'));
    if (pkg.version !== lock[path]?.version || !lock[path]?.license) throw new Error(`Unexpected license metadata for ${path}`);
    const files = readdirSync(join(root, path)).filter((file) => /^(license|licence|copying|notice|copyright)([._-]|$)/i.test(file));
    const texts = sorted(files).map((file) => readText(join(root, path, file)).trim());
    if (pkg.name === '@tauri-apps/plugin-dialog') {
      texts.push(readText(join(supplements, 'tauri-dialog-MIT.txt')).trim());
    }
    if (!files.some((file) => !file.endsWith('.spdx')) && pkg.name !== '@tauri-apps/plugin-dialog') {
      throw new Error(`Missing packaged license text for ${pkg.name} ${pkg.version}`);
    }
    return `${pkg.name} ${pkg.version} — ${lock[path].license}\n\n${texts.join('\n\n')}`;
  });
  return { sections, count: packages.length };
}

async function generate([report, runtimeTree, dist, supplements]) {
  const rust = await rustNotices(readJson(report), runtimeTree);
  const frontend = frontendNotices(dist, supplements);
  const installerNotices = ['WiX-3.14.1.txt', 'NSIS-3.13.txt', 'nsis-tauri-utils-0.5.3-MIT.txt']
    .map((file) => `${basename(file, '.txt')}\n\n${readText(join(supplements, file)).trim()}`);
  const notice = [
    'Tracelyn third-party notices for Windows x64',
    'Tracelyn’s own license is in LICENSE.txt. These notices cover components of the application and its Windows installers.',
    `Rust dependency notices include the normal Windows target graph and the build dependencies reported by cargo-about (${rust.count} crates). The Rust standard library notice is in ${rustReport}. Components may offer a choice of licenses.`,
    'Source code for MPL 2.0 components\n\n' + rust.source.join('\n'),
    'Installer component source code\n\nWiX 3.14.1 — https://github.com/wixtoolset/wix3/tree/wix3141rtm\nNSIS 3.13 — https://github.com/kichik/nsis/tree/v313\nTauri NSIS utilities 0.5.3 — https://github.com/tauri-apps/nsis-tauri-utils/tree/nsis_tauri_utils-v0.5.3',
    'The SQLite engine bundled by libsqlite3-sys is in the public domain. https://sqlite.org/copyright.html',
    ...frontend.sections, ...installerNotices, ...rust.sections,
  ].join('\n\n' + '-'.repeat(72) + '\n\n');

  mkdirSync(output, { recursive: true });
  writeFileSync(join(output, noticeName), notice + '\n');
  copyFileSync(join(supplements, rustReport), join(output, rustReport));
  const files = Object.fromEntries([noticeName, rustReport].map((name) => [name, fingerprint(join(output, name))]));
  writeFileSync(join(output, 'inputs.json'), JSON.stringify({ inputs: inputs(), files }, null, 2) + '\n');
  console.log(`Wrote Windows notices for ${rust.count} Rust crates and ${frontend.count} npm packages`);
}

const [mode, ...args] = process.argv.slice(2);
if (mode === '--generate' && args.length === 4) {
  await generate(args.map((path) => resolve(path)));
} else if (mode === '--check' && !args.length) {
  const recorded = readJson(join(output, 'inputs.json'));
  const current = inputs();
  for (const [path, digest] of Object.entries(current)) {
    if (recorded.inputs[path] !== digest) throw new Error(`Windows notices need regeneration after changes to ${path}`);
  }
  for (const file of [noticeName, rustReport]) {
    if (recorded.files[file] !== fingerprint(join(output, file))) throw new Error(`Windows notice file failed verification: ${file}`);
  }
} else {
  throw new Error('Usage: node scripts/windows-notices.mjs --check | --generate <cargo-about JSON> <Cargo tree> <Vite output> <supplemental notices>');
}
