// Une seule version partout. Usage : node tools/version.mjs [x.y.z]
// Sans argument : vérifie. Avec argument : écrit la version puis vérifie. Avec un tag (vX.Y.Z) : vérifie qu'il correspond.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const read = (f) => readFileSync(join(root, f), 'utf8');
const crates = 'vector|vector-core|vector-engine';
/** Chaque motif encadre le numéro de version par deux groupes. */
const places = [
  ['Cargo.toml', /(\[workspace\.package\]\s+version = ")([^"]+)(")/g, 1],
  ['Cargo.lock', new RegExp(`(name = "(?:${crates})"\\s+version = ")([^"]+)(")`, 'g'), 3],
  ['ui/package.json', /("name": "vector-ui",[\s\S]*?"version": ")([^"]+)(")/g, 1],
  ['ui/package-lock.json', /("name": "vector-ui",\s+"version": ")([^"]+)(")/g, 2],
];
const arg = process.argv[2];
if (arg && !/^v?\d+\.\d+\.\d+$/.test(arg)) throw new Error(`Version invalide : ${arg}`);
if (arg && !arg.startsWith('v')) for (const [f, re] of places) writeFileSync(join(root, f), read(f).replace(re, `$1${arg}$3`));

const seen = places.flatMap(([f, re, n]) => {
  const v = [...read(f).matchAll(re)].map((m) => m[2]);
  if (v.length !== n) throw new Error(`${f} : ${v.length} version(s) trouvée(s), ${n} attendue(s)`);
  return v.map((x) => [f, x]);
});
const want = arg?.replace(/^v/, '') ?? seen[0][1];
const wrong = seen.filter(([, v]) => v !== want);
if (wrong.length) throw new Error(`Versions différentes de ${want} : ${wrong.map(([f, v]) => `${f} (${v})`).join(', ')}`);
console.log(want);
