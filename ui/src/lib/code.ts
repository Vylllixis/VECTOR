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

/** Base64 ordinaire : « _ » et « * » seraient pris pour de la mise en forme par Discord, et retirés. */
export async function encode(p: Profile): Promise<string> {
  const packed = await through(new TextEncoder().encode(JSON.stringify(p)), new CompressionStream('deflate'));
  return HEAD + btoa(String.fromCharCode(...packed)).replace(/=+$/, '');
}

const LINES = 100;
/** Codes possibles après l'en-tête : la première ligne, puis les suivantes ajoutées une à une, si une messagerie a coupé le code. */
function* candidates(rest: string): Generator<string> {
  const lines = rest.split('\n', LINES * 2);
  let code = '';
  for (const raw of lines) {
    const line = code ? raw.replace(/^[>\s]+/, '').trimEnd() : raw.trimEnd();
    if (code && !line) continue;
    const part = /^[A-Za-z0-9+/]*/.exec(line)?.[0] ?? '';
    if (!part) return;
    yield (code += part);
    if (part.length < line.length) return; // autre chose suit sur la ligne : le code est fini
  }
}

/** Texte du profil contenu dans un message, même entouré de mots ou coupé par des retours à la ligne. À valider ensuite par le moteur. */
export async function decode(message: string): Promise<string> {
  if (message.length > MAX) throw 'Ce texte est trop long pour un profil.';
  // Caractères invisibles ajoutés par certaines messageries.
  const text = message.replace(/[\u200B-\u200D\u2060\uFEFF]/g, '').trim();
  const file = text.replace(/^```\w*\s*/, '');
  if (file.startsWith('{')) return file.endsWith('```') ? file.slice(0, -3) : file; // le contenu d'un fichier exporté
  if (!text.includes(HEAD)) throw /VECTOR\d+\./.test(text) ? 'Ce code vient d’une version plus récente de VECTOR : mettez VECTOR à jour pour l’ouvrir.' : 'Aucun code de profil dans ce texte. Un code commence par « VECTOR1. ».';
  // Un message peut citer l'en-tête, ou contenir un premier envoi tronqué : le premier code entier est pris.
  for (const rest of text.split(HEAD, 20).slice(1)) {
    for (const code of candidates(rest)) {
      try {
        const bytes = Uint8Array.from(atob(code), (c) => c.charCodeAt(0));
        return new TextDecoder('utf-8', { fatal: true }).decode(await through(bytes, new DecompressionStream('deflate'), MAX));
      } catch {
        // essai suivant
      }
    }
  }
  throw 'Ce code est incomplet ou abîmé : demandez à le recevoir de nouveau, en entier.';
}
