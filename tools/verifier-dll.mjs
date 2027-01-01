// Contrôle qu'un .exe ne cherche ses DLL liées que dans le dossier système (DependentLoadFlags = 0x800).
// Usage : node tools/verifier-dll.mjs <fichier.exe>…
import { readFileSync } from 'node:fs';

const SYSTEM32 = 0x800;
export function loadFlags(b) {
  const pe = b.readUInt32LE(0x3c);
  const opt = pe + 24;
  if (b.toString('latin1', pe, pe + 2) !== 'PE' || b.readUInt16LE(opt) !== 0x20b) throw new Error('pas un exécutable 64 bits');
  const rva = b.readUInt32LE(opt + 112 + 10 * 8); // répertoire 10 : configuration de chargement
  if (!rva) return 0;
  const first = opt + b.readUInt16LE(pe + 20);
  for (let i = 0; i < b.readUInt16LE(pe + 6); i++) {
    const s = first + i * 40;
    const start = b.readUInt32LE(s + 12);
    if (rva >= start && rva < start + b.readUInt32LE(s + 8)) return b.readUInt16LE(rva - start + b.readUInt32LE(s + 20) + 78);
  }
  return 0;
}

const files = process.argv.slice(2);
if (!files.length) throw new Error('Indiquez au moins un fichier .exe');
for (const f of files) {
  const v = loadFlags(readFileSync(f));
  console.log(`${v === SYSTEM32 ? 'ok   ' : 'ÉCHEC'} ${f} : 0x${v.toString(16)}`);
  if (v !== SYSTEM32) process.exitCode = 1;
}
