import type { Pad3D } from './pad3d';

/** Manette 3D gardée un moment après avoir quitté l'écran : revenir sur une page ne recharge pas le modèle. */
interface Kept { canvas: HTMLCanvasElement; pad: Promise<Pad3D> }
let kept: Kept | null = null;
let timer = 0;
/** Passé ce délai, la mémoire de la carte graphique est rendue : elle peut servir à un jeu. */
const KEEP_MS = 60_000;

const drop = (k: Kept): void => {
  if (kept === k) kept = null;
  k.canvas.remove();
  void k.pad.then((p) => p.dispose(), () => {});
};

/** Place la manette dans `host`. Chargée à la demande : sans vue 3D, elle ne coûte ni mémoire ni démarrage. */
export function borrowPad(host: HTMLElement): Kept {
  clearTimeout(timer);
  if (!kept) {
    const canvas = document.createElement('canvas');
    const k: Kept = { canvas, pad: import('./pad3d').then((m) => m.Pad3D.create(canvas)) };
    k.pad.catch(() => drop(k));
    // Carte graphique réinitialisée pendant que la manette attend : la prochaine vue repart de zéro.
    canvas.addEventListener('webglcontextlost', () => kept === k && drop(k));
    kept = k;
  }
  host.prepend(kept.canvas);
  return kept;
}

/** Rend la manette. `now` : la vue 3D vient d'être désactivée, rien n'est gardé. */
export function returnPad(k: Kept, host: HTMLElement, now: boolean): void {
  if (kept !== k || k.canvas.parentElement !== host) return; // perdue, ou déjà affichée ailleurs
  k.canvas.remove();
  if (now) return drop(k);
  void k.pad.then((p) => p.look('front', true), () => {}); // la prochaine page la retrouve de face
  clearTimeout(timer);
  timer = window.setTimeout(() => drop(k), KEEP_MS);
}
