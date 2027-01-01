import { describe, expect, it } from 'vitest';
import { decode, encode, MESSAGE } from './code';
import type { Profile, StickConfig } from './types';

const stick = { deadzone: { mode: 'radial', innerX: 0.05123, innerY: 0.05123 }, curve: { kind: 'points', points: Array.from({ length: 16 }, (_, i) => [i / 15, (i / 15) ** 1.73]) }, free: Array.from({ length: 32 }, (_, i) => 1 + Math.sin(i) / 7) } as unknown as StickConfig;
const p = { schema: 2, id: 'essai', name: 'Éric « précis » 🎮', description: 'Note\nsur deux lignes', left: stick, right: stick, buttons: Array.from({ length: 16 }, () => null) } as unknown as Profile;

describe('code de partage', () => {
  it('rend le profil exact, dans un message ordinaire', async () => {
    const c = await encode(p);
    expect(c).toMatch(/^VECTOR1\.[\w-]+$/);
    for (const m of [c, `  ${c}\n`, `Tiens, essaie ça : ${c} dis-moi !`, `\`\`\`\n${c}\n\`\`\``, `${c}\nÀ plus tard`]) expect(JSON.parse(await decode(m))).toEqual(p);
  });
  it('recolle un code coupé en lignes, cité ou non', async () => {
    const c = await encode(p);
    for (const join of ['\n', '\r\n', '\n> ']) expect(JSON.parse(await decode((c.match(/.{1,70}/g) ?? []).join(join)))).toEqual(p);
  });
  it('tient dans un message', async () => {
    expect((await encode(p)).length).toBeLessThan(MESSAGE);
  });
  it('accepte aussi le contenu d’un fichier exporté', async () => {
    expect(await decode(' {"schema":2}')).toBe('{"schema":2}');
  });
  it('refuse un code tronqué, modifié ou étranger', async () => {
    const c = await encode(p);
    const mid = Math.floor(c.length / 2);
    for (const bad of [c.slice(0, -6), c.slice(0, mid), 'VECTOR1.', `${c.slice(0, mid)}${c[mid] === 'A' ? 'B' : 'A'}${c.slice(mid + 1)}`]) await expect(decode(bad), bad.slice(-20)).rejects.toMatch(/incomplet ou abîmé/);
    await expect(decode('bonjour')).rejects.toMatch(/Aucun code/);
    await expect(decode('VECTOR2.abc')).rejects.toMatch(/plus récente/);
  });
  it('arrête un code qui se gonfle sans fin', async () => {
    const big = { ...p, description: 'a'.repeat(5_000_000) };
    const c = await encode(big);
    expect(c.length).toBeLessThan(20_000);
    await expect(decode(c)).rejects.toMatch(/incomplet ou abîmé/);
  });
});
