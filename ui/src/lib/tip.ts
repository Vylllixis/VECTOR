/** Infobulle accessible : survol et focus clavier, repositionnée dans la fenêtre, fermée par Échap. */
export function tip(node: HTMLElement, text: string) {
  let el: HTMLDivElement | null = null;
  let timer = 0;
  const id = `tip-${Math.random().toString(36).slice(2)}`;
  const hide = (): void => {
    clearTimeout(timer);
    el?.remove();
    el = null;
    node.removeAttribute('aria-describedby');
  };
  const show = (): void => {
    if (el || !text) return;
    el = document.createElement('div');
    el.className = 'tip';
    el.role = 'tooltip';
    el.id = id;
    el.textContent = text;
    document.body.append(el);
    node.setAttribute('aria-describedby', id);
    const r = node.getBoundingClientRect();
    const t = el.getBoundingClientRect();
    el.style.left = `${Math.max(8, Math.min(innerWidth - t.width - 8, r.left + r.width / 2 - t.width / 2))}px`;
    el.style.top = `${r.bottom + t.height + 12 < innerHeight ? r.bottom + 7 : Math.max(8, r.top - t.height - 7)}px`;
  };
  const enter = (): void => {
    timer = window.setTimeout(show, 250);
  };
  const key = (e: KeyboardEvent): void => {
    if (e.key !== 'Escape' || !el) return;
    hide();
    e.preventDefault(); // cet Échap a servi : il ne ferme rien d'autre
  };
  const focus = (): void => {
    if (node.matches(':focus-visible')) show();
  };
  const on: [string, EventListener][] = [['pointerenter', enter], ['pointerleave', hide], ['pointerdown', hide], ['focus', focus], ['blur', hide], ['keydown', key as EventListener]];
  for (const [n, f] of on) node.addEventListener(n, f);
  return {
    update(t: string) {
      text = t;
      if (!t) hide();
      else if (el) el.textContent = t;
    },
    destroy() {
      hide();
      for (const [n, f] of on) node.removeEventListener(n, f);
    },
  };
}
