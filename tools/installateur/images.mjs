// Dessine les deux images de l'installateur à partir du logo de VECTOR. Usage : node tools/installateur/images.mjs
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const out = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'src-tauri', 'nsis');
const CYAN = [84, 214, 255], VIOLET = [167, 139, 250], WHITE = [241, 245, 249];
const TOP = [16, 22, 31], LOW = [9, 12, 17];
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const segment = (x, y, ax, ay, bx, by) => {
  const t = Math.min(1, Math.max(0, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2)));
  return Math.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay));
};

/** Logo centré en (0, 0) pour un rayon d'anneau de 1 : couleur, ou null hors du tracé. */
function logo(x, y) {
  if (Math.hypot(x - 0.58, y + 0.58) < 0.23) return WHITE;
  if (segment(x, y, 0, 0, 0.58, -0.58) < 0.085) return VIOLET;
  const [a, b] = [Math.abs(x), Math.abs(y)];
  if (Math.abs(Math.hypot(x, y) - 1) < 0.065 || (Math.min(a, b) < 0.045 && Math.max(a, b) > 0.75 && Math.max(a, b) < 1.25)) return CYAN;
  return null;
}

/** BMP 24 bits, seul format lu par NSIS. Chaque pixel est la moyenne de 36 points. */
function bmp(file, w, h, cx, cy, r, back) {
  const row = Math.ceil((w * 3) / 4) * 4;
  const b = Buffer.alloc(54 + row * h);
  b.write('BM');
  b.writeUInt32LE(b.length, 2);
  b.writeUInt32LE(54, 10);
  b.writeUInt32LE(40, 14);
  b.writeInt32LE(w, 18);
  b.writeInt32LE(h, 22);
  b.writeUInt16LE(1, 26);
  b.writeUInt16LE(24, 28);
  b.writeUInt32LE(row * h, 34);
  const n = 6;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const c = [0, 0, 0];
    for (let i = 0; i < n * n; i++) {
      const [px, py] = [x + ((i % n) + 0.5) / n, y + (Math.floor(i / n) + 0.5) / n];
      (logo((px - cx) / r, (py - cy) / r) ?? back(px / w, py / h)).forEach((v, k) => (c[k] += v / (n * n)));
    }
    const at = 54 + (h - 1 - y) * row + x * 3;
    [b[at], b[at + 1], b[at + 2]] = [c[2], c[1], c[0]].map(Math.round);
  }
  writeFileSync(join(out, file), b);
}

bmp('cote.bmp', 164, 314, 82, 128, 44, (_, v) => mix(TOP, LOW, v));
bmp('entete.bmp', 150, 57, 121, 28.5, 16, () => [16, 22, 31]);
