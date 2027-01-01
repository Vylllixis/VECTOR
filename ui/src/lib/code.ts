import type { Profile } from './types';

/** Un profil en un seul mot, à coller dans une conversation. Le chiffre est la version de ce format. */
const HEAD = 'VECTOR1.';
/** Limite d'un message Discord, avec de la marge pour quelques mots. */
export const MESSAGE = 1900;
/** Comme un fichier de profil : au-delà, ce n'en est pas un. Évite aussi un texte court qui se gonflerait sans fin. */
const MAX = 262144;

async function through(data: Uint8Array<ArrayBuffer>, how: GenericTransformStream, max = Infinity): Promise<Uint8Array<ArrayBuffer>> {
  const parts: Uint8Array<ArrayBuffer>[] = [];
  let size = 0;
  const from = new Blob([data]).stream().pipeThrough(how as ReadableWritablePair<Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>>);
  for (const r = from.getReader(); ; ) {
    const { done, value } = await r.read();
    if (done) break;
    size += value.length;
    if (size > max) {
      await r.cancel();
      throw new Error('trop long');
    }
    parts.push(value);
  }
  return new Uint8Array(await new Blob(parts).arrayBuffer());
}

export async function encode(p: Profile): Promise<string> {
  const packed = await through(new TextEncoder().encode(JSON.stringify(p)), new CompressionStream('deflate'));
  return HEAD + btoa(String.fromCharCode(...packed)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

/** Texte du profil contenu dans un message, même entouré de mots ou coupé par des retours à la ligne. À valider ensuite par le moteur. */
export async function decode(message: string): Promise<string> {
  const text = message.trim();
  if (text.startsWith('{')) return text; // le contenu d'un fichier exporté
  const at = text.indexOf(HEAD);
  if (at < 0) throw /VECTOR\d+\./.test(text) ? 'Ce code vient d’une version plus récente de VECTOR : mettez VECTOR à jour pour l’ouvrir.' : 'Aucun code de profil dans ce texte. Un code commence par « VECTOR1. ».';
  const rest = text.slice(at + HEAD.length);
  // D'abord le premier mot ; sinon, un code que la messagerie a coupé en plusieurs lignes.
  for (const code of [/^[\w-]*/.exec(rest)?.[0] ?? '', /^[\w-]*(?:\s*\n[>\s]*[\w-]+)*/.exec(rest)?.[0].replace(/[>\s]/g, '') ?? '']) {
    try {
      const bytes = Uint8Array.from(atob(code.replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0));
      return new TextDecoder('utf-8', { fatal: true }).decode(await through(bytes, new DecompressionStream('deflate'), MAX));
    } catch {
      // essai suivant
    }
  }
  throw 'Ce code est incomplet ou abîmé : demandez à le recevoir de nouveau, en entier.';
}
