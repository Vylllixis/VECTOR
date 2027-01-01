/**
 * Liste dont le choix agit aussitôt. Sous Windows, une flèche sur une liste fermée valide chaque ligne traversée :
 * ici elle ouvre la liste, et seul Entrée ou un clic choisit.
 */
export function picker(list: HTMLSelectElement) {
  const open = (): boolean => {
    try {
      return list.matches(':open');
    } catch {
      return false; // WebView2 trop ancien pour ce sélecteur
    }
  };
  const key = (e: KeyboardEvent): void => {
    if (e.ctrlKey || e.altKey || e.metaKey || open()) return;
    const moves = e.key.startsWith('Arrow') || ['Home', 'End', 'PageUp', 'PageDown'].includes(e.key) || (e.key.length === 1 && e.key !== ' ');
    if (!moves) return;
    e.preventDefault();
    try {
      list.showPicker();
    } catch {
      // Ouverture refusée : Espace reste possible, et rien n'a changé.
    }
  };
  list.addEventListener('keydown', key);
  return { destroy: () => list.removeEventListener('keydown', key) };
}
