import { describe, expect, it } from 'vitest';
import changelog from '../../../CHANGELOG.md?raw';
import { version } from '../../package.json';
import { blocks, inline, versions } from './notes';

describe('notes de version', () => {
  it('reconnaît gras, code et liens', () => {
    expect(inline('Un **mot** et `code`, [ici](https://exemple.fr).')).toEqual([
      { text: 'Un ', kind: 'plain' }, { text: 'mot', kind: 'strong' }, { text: ' et ', kind: 'plain' }, { text: 'code', kind: 'code' }, { text: ', ici.', kind: 'plain' },
    ]);
  });
  it('garde tel quel ce qui n’est pas reconnu', () => {
    for (const s of ['2 * 3 ** 4', '<img src=x onerror=alert(1)>', '**ouvert', '`ouvert']) expect(inline(s).map((p) => p.text).join('')).toBe(s);
  });
  it('recolle les lignes coupées et s’arrête à l’installation', () => {
    const b = blocks('Intro\nsuite.\n\n### Ajouté\n- Un\n  deux\n- Trois\n\n## Installer\n1. Non');
    expect(b.map((x) => x.kind)).toEqual(['text', 'title', 'list']);
    expect(b[0]).toEqual({ kind: 'text', parts: [{ text: 'Intro suite.', kind: 'plain' }] });
    expect(b[2]).toEqual({ kind: 'list', items: [[{ text: 'Un deux', kind: 'plain' }], [{ text: 'Trois', kind: 'plain' }]] });
  });
  it('lit notre journal en entier', () => {
    const all = versions(changelog);
    expect(all.length).toBe(changelog.match(/^## \[\d/gm)?.length);
    expect(all[0]?.version).toBe(version);
    for (const v of all) {
      expect(v.blocks.length, v.version).toBeGreaterThan(0);
      expect(JSON.stringify(v.blocks), v.version).not.toMatch(/\*\*|\]\(|https:/);
    }
  });
});
