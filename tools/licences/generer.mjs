// Rassemble les licences des composants embarqués dans docs/LICENCES-TIERS.txt. Usage : node tools/licences/generer.mjs
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const target = 'x86_64-pc-windows-msvc';
const meta = (cwd) => JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', target], { cwd, maxBuffer: 1e9 }));
const comps = new Map();
for (const dir of [root, join(root, 'tools', 'vector-verify')]) {
  const m = meta(dir);
  const nodes = new Map(m.resolve.nodes.map((n) => [n.id, n]));
  const pk = new Map(m.packages.map((p) => [p.id, p]));
  // Dépendances normales seulement : outils de construction, macros et tests ne sont pas distribués.
  const seen = new Set();
  const walk = (id) => {
    if (seen.has(id)) return;
    seen.add(id);
    for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null) && !pk.get(d.pkg).targets.some((t) => t.kind.includes('proc-macro'))) walk(d.pkg);
  };
  m.workspace_members.forEach(walk);
  for (const id of seen) {
    const p = pk.get(id);
    if (p.source) comps.set(`${p.name} ${p.version}`, { license: p.license ?? 'voir fichier', url: p.repository ?? '', dir: dirname(p.manifest_path) });
  }
}
for (const n of ['svelte', '@tauri-apps/api', 'three']) {
  const d = join(root, 'ui', 'node_modules', n);
  const p = JSON.parse(readFileSync(join(d, 'package.json'), 'utf8'));
  comps.set(`${p.name} ${p.version}`, { license: p.license, url: typeof p.repository === 'string' ? p.repository : (p.repository?.url ?? ''), dir: d });
}
const texts = new Map();
const missing = [];
for (const [name, c] of comps) {
  const files = readdirSync(c.dir).filter((f) => /^(licen[cs]e|copying|notice|unlicense)/i.test(f) && !/spdx$/i.test(f)).filter((f) => existsSync(join(c.dir, f)));
  let n = 0;
  for (const f of files) {
    try {
      const t = readFileSync(join(c.dir, f), 'utf8').replace(/\r/g, '').trim();
      texts.set(t, [...(texts.get(t) ?? []), name]);
      n++;
    } catch { /* dossier de licences */ }
  }
  if (!n) missing.push(name);
}
const extra = join(root, 'tools', 'licences', 'textes');
for (const f of existsSync(extra) ? readdirSync(extra) : []) texts.set(readFileSync(join(extra, f), 'utf8').replace(/\r/g, '').trim(), [f.replace(/\.txt$/, '')]);
const list = [...comps].sort(([a], [b]) => a.localeCompare(b));
const out = [
  'COMPOSANTS TIERS EMBARQUÉS DANS VECTOR', '',
  ...list.map(([n, c]) => `${n} | ${c.license} | ${c.url}`), '',
  missing.length ? `Paquets publiés sans fichier de licence, soumis à la licence indiquée ci-dessus :\n${missing.sort().join(', ')}` : '', '',
  ...[...texts].flatMap(([t, n]) => ['='.repeat(78), [...new Set(n)].sort().join(', '), '-'.repeat(78), t, '']),
].join('\n');
writeFileSync(join(root, 'docs', 'LICENCES-TIERS.txt'), out);
console.log(`${comps.size} composants, ${texts.size} textes, ${missing.length} sans fichier : ${missing.join(', ')}`);
