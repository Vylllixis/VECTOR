<script lang="ts">
  import { onMount } from 'svelte';
  import { app, live, onFrame, type Page } from './app.svelte';
  import type { Side } from './types';

  let root: SVGSVGElement;
  const go = (page: Page, side?: Side): void => {
    if (side) app.side = side;
    app.page = page;
  };
  const press = (f: () => void) => ({
    role: 'button' as const,
    tabindex: 0,
    onclick: f,
    onkeydown: (e: KeyboardEvent) => {
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); f(); }
    },
  });
  const face = [
    { b: 0x1000, x: 462, y: 196, l: 'A' }, { b: 0x2000, x: 494, y: 164, l: 'B' },
    { b: 0x4000, x: 430, y: 164, l: 'X' }, { b: 0x8000, x: 462, y: 132, l: 'Y' },
  ];
  onMount(() => {
    const q = <T extends Element>(s: string): T => root.querySelector(s) as T;
    const [ls, rs, lt, rt] = [q<SVGGElement>('#ls'), q<SVGGElement>('#rs'), q<SVGRectElement>('#lt'), q<SVGRectElement>('#rt')];
    const btns = [...root.querySelectorAll<SVGElement>('[data-b]')].map((el) => [el, Number(el.dataset.b)] as const);
    let last = '';
    return onFrame(() => {
      const r = live.frame?.raw;
      if (!r) return;
      const k = `${r.left.x},${r.left.y},${r.right.x},${r.right.y},${r.lt},${r.rt},${r.buttons}`;
      if (k === last) return;
      last = k;
      ls.style.transform = `translate(${r.left.x * 13}px, ${-r.left.y * 13}px)`;
      rs.style.transform = `translate(${r.right.x * 13}px, ${-r.right.y * 13}px)`;
      lt.style.transform = `scaleX(${r.lt})`;
      rt.style.transform = `scaleX(${r.rt})`;
      for (const [el, b] of btns) el.classList.toggle('on', (r.buttons & b) !== 0);
    });
  });
</script>

<svg bind:this={root} viewBox="60 20 520 380" role="group" aria-label="Manette. Sélectionnez une zone pour ouvrir ses réglages.">
  <g class="hit" aria-label="Gâchette LT" {...press(() => go('triggers'))}>
    <rect class="part" x="148" y="42" width="96" height="16" rx="8" /><rect id="lt" class="fill" x="150" y="44" width="92" height="12" rx="6" /><text x="132" y="54">LT</text>
  </g>
  <g class="hit" aria-label="Gâchette RT" {...press(() => go('triggers'))}>
    <rect class="part" x="396" y="42" width="96" height="16" rx="8" /><rect id="rt" class="fill" x="398" y="44" width="92" height="12" rx="6" /><text x="508" y="54">RT</text>
  </g>
  <g class="hit" aria-label="Bumper gauche LB" {...press(() => go('buttons'))}><path class="part" data-b={0x0100} d="M140 84c18-12 52-18 104-18v14c-46 0-80 5-98 15z" /><text x="122" y="88">LB</text></g>
  <g class="hit" aria-label="Bumper droit RB" {...press(() => go('buttons'))}><path class="part" data-b={0x0200} d="M500 84c-18-12-52-18-104-18v14c46 0 80 5 98 15z" /><text x="518" y="88">RB</text></g>
  <path class="body" d="M320 88h88c38 0 72 6 92 22 24 19 40 72 52 134 10 54 14 98-4 116-14 14-38 10-56-8l-44-46c-12-12-26-18-46-18H238c-20 0-34 6-46 18l-44 46c-18 18-42 22-56 8-18-18-14-62-4-116 12-62 28-115 52-134 20-16 54-22 92-22z" />
  <path class="seam" d="M150 122c30-12 60-14 90-14h160c30 0 60 2 90 14M118 330c18-42 44-66 78-74M522 330c-18-42-44-66-78-74" />
  <g class="hit" aria-label="Stick gauche" {...press(() => go('lab', 'left'))}>
    <circle class="well" cx="178" cy="164" r="38" /><g id="ls"><circle class="part" data-b={0x0040} cx="178" cy="164" r="24" /><circle class="cap" cx="178" cy="164" r="15" /></g>
  </g>
  <g class="hit" aria-label="Stick droit" {...press(() => go('lab', 'right'))}>
    <circle class="well" cx="396" cy="246" r="38" /><g id="rs"><circle class="part" data-b={0x0080} cx="396" cy="246" r="24" /><circle class="cap" cx="396" cy="246" r="15" /></g>
  </g>
  <g class="hit" aria-label="Croix directionnelle" {...press(() => go('buttons'))}>
    <circle class="well" cx="244" cy="246" r="36" />
    <path class="part" data-b={0x0001} d="M235 236v-20h18v20l-9 9z" /><path class="part" data-b={0x0002} d="M235 256v20h18v-20l-9-9z" />
    <path class="part" data-b={0x0004} d="M234 237h-20v18h20l9-9z" /><path class="part" data-b={0x0008} d="M254 237h20v18h-20l-9-9z" />
  </g>
  <g class="hit" aria-label="Boutons A, B, X, Y" {...press(() => go('buttons'))}>
    {#each face as f (f.b)}<circle class="part" data-b={f.b} cx={f.x} cy={f.y} r="15" /><text class="in" x={f.x} y={f.y + 4}>{f.l}</text>{/each}
  </g>
  <g class="hit" aria-label="Boutons Vue et Menu" {...press(() => go('buttons'))}>
    <rect class="part" data-b={0x0020} x="274" y="150" width="24" height="12" rx="6" /><rect class="part" data-b={0x0010} x="342" y="150" width="24" height="12" rx="6" />
  </g>
  <circle class="seam" cx="320" cy="124" r="13" />
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; max-height: 440px; }
  .body { fill: var(--surface); stroke: var(--line2); stroke-width: 1.5; }
  .seam { fill: none; stroke: var(--line); stroke-width: 1.25; }
  .well { fill: var(--bg); stroke: var(--line2); stroke-width: 1.25; }
  .part { fill: var(--raised); stroke: var(--line2); stroke-width: 1.25; transition: fill var(--t1), stroke var(--t1); }
  .cap { fill: none; stroke: var(--line2); }
  .fill { fill: var(--accent); transform-box: fill-box; transform-origin: left; transform: scaleX(0); }
  #rt { transform-origin: right; }
  .part:global(.on) { fill: var(--accent); stroke: var(--accent); }
  .hit { cursor: pointer; outline: none; }
  .hit:hover .part:not(:global(.on)), .hit:hover .well { stroke: var(--text2); }
  .hit:focus-visible .part, .hit:focus-visible .well { stroke: var(--accent); stroke-width: 2.5; }
  text { fill: var(--text2); font: 600 12px var(--ui); text-anchor: middle; }
  text.in { fill: var(--text); pointer-events: none; }
  /* Seulement le texte écrit sur la pièce : LB et RB sont à côté, sur le fond de la page. */
  .part:global(.on) + text.in { fill: var(--on-accent); }
</style>
