<script lang="ts">
  import { app } from '../lib/app.svelte';
  import Field from '../lib/Field.svelte';
  import Icon from '../lib/Icon.svelte';
  import { DEADZONES, SHAPES, CURVES } from '../lib/labels';
  import { inner, num, pct, signed } from '../lib/format';
  import Section from '../lib/Section.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import ShapeEditor from '../lib/ShapeEditor.svelte';
  import Toggle from '../lib/Toggle.svelte';
  import type { DeadzoneMode, Shape } from '../lib/types';

  let c = $derived(app.draft[app.side]);
  let d = $derived(app.defaults.stick);
  let p = $derived(app.previews[app.side]);
  /** Liés par choix, et seulement si les deux axes sont égaux : une valeur verticale différente doit se voir. */
  let link = $state(true);
  let same = $derived(c.deadzone.innerX === c.deadzone.innerY && c.deadzone.outerX === c.deadzone.outerY && c.antiDeadzone.x === c.antiDeadzone.y);
  let linked = $derived(link && same);
  const relink = (on: boolean): void => {
    link = on;
    if (on && !same) app.editStick('lier', (s) => { s.deadzone.innerY = s.deadzone.innerX; s.deadzone.outerY = s.deadzone.outerX; s.antiDeadzone.y = s.antiDeadzone.x; });
  };
  const shapeLabel = (s: Shape): string => (s.kind === 'hybrid' ? `Cercle–carré ${pct(s.hybrid, 0)}` : (SHAPES.find((x) => x.id === s.kind)?.label ?? ''));
  /** Un axe réglé seul reste seul, même si sa valeur passe par celle de l'autre pendant le geste. */
  const alone = (): void => { if (!linked) link = false; };
  const dz = (axis: 'X' | 'Y', which: 'inner' | 'outer', v: number): void => {
    alone();
    app.editStick(`dz.${which}${linked ? '' : axis}`, (s) => {
      if (linked || axis === 'X') s.deadzone[`${which}X`] = v;
      if (linked || axis === 'Y') s.deadzone[`${which}Y`] = v;
      if (which === 'inner' && v > 0 && s.deadzone.mode === 'none') s.deadzone.mode = 'radial';
    });
  };
  /** Un but, et l'endroit qui le règle. Rien n'est changé : la section s'ouvre et prend le focus. */
  const GOALS: { want: string; use: string; go: 'calibration' | 'curves' | 's-output' | 's-magnet' | 's-dead' }[] = [
    { want: 'Supprimer un tremblement au repos', use: 'Calibration', go: 'calibration' },
    { want: 'Être plus précis près du centre', use: 'Courbes', go: 'curves' },
    { want: 'Aller plus loin en diagonale', use: 'Forme de sortie : cercle–carré ou carré', go: 's-output' },
    { want: 'Aller parfaitement droit quand je vise presque droit', use: 'Aimant d’angle', go: 's-magnet' },
    { want: 'Ignorer les petits écarts sur l’autre axe', use: 'Zones mortes : mode Axiale, puis Intérieure', go: 's-dead' },
  ];
  const reach = (go: (typeof GOALS)[number]['go']): void => {
    if (go === 'calibration' || go === 'curves') return void (app.page = go);
    const s = document.getElementById(go) as HTMLDetailsElement | null;
    if (!s) return;
    s.open = true;
    s.querySelector('summary')?.focus({ preventScroll: true });
    s.scrollIntoView({ block: 'start' });
  };
  const anti = (axis: 'x' | 'y', v: number): void => {
    alone();
    app.editStick(`anti.${linked ? '' : axis}`, (s) => {
      if (linked || axis === 'x') s.antiDeadzone.x = v;
      if (linked || axis === 'y') s.antiDeadzone.y = v;
    });
  };
</script>

{#each p?.warnings ?? [] as w (w)}<div class="pad"><div class="note warn"><Icon name="warn" /><span>{w}</span></div></div>{/each}

<Section title="Je veux…" summary="Par où commencer">
  <ul class="goals">{#each GOALS as g (g.want)}<li><button onclick={() => reach(g.go)}><span>{g.want}</span><span class="dim small">{g.use}</span></button></li>{/each}</ul>
</Section>

<Section id="s-output" title="Forme de sortie" open summary={shapeLabel(c.output)}>
  <ShapeEditor label="Contour cible" shape={c.output} def={d.output} onedit={(k, f) => app.editStick(`output.${k}`, (s) => f(s.output))} />
</Section>

<Section id="s-magnet" title="Aimant d’angle" open summary={c.magnet.enabled ? `${c.magnet.directions} directions, ${num(c.magnet.angleDeg, 1)}°` : 'Désactivé'}>
  <Toggle label="Caler le stick sur les axes" checked={c.magnet.enabled} hint="Presque à droite devient parfaitement à droite." tech="Agit sur la direction seule : la course n’est pas modifiée et aucune zone morte n’est ajoutée. L’aide est la même au centre et en butée, contrairement à la zone morte axiale." onchange={(v) => app.editStick('mg', (s) => (s.magnet.enabled = v))} />
  {#if c.magnet.enabled}
    <div class="pick"><span>Directions</span><Segmented label="Directions" value={String(c.magnet.directions)} options={[{ id: '4', label: '4' }, { id: '8', label: '8' }]} onchange={(v) => app.editStick('mgd', (s) => { const m = s.magnet; m.directions = v === '8' ? 8 : 4; const max = 180 / m.directions; m.angleDeg = Math.min(m.angleDeg, max - 1); m.blendDeg = Math.min(m.blendDeg, max - m.angleDeg); })} /></div>
    <Field label="Angle" value={c.magnet.angleDeg} def={d.magnet.angleDeg} min={0} max={Math.min(30, 180 / c.magnet.directions - 1)} step={0.1} unit="deg" hint="De chaque côté de l’axe." tech="Tout ce qui se trouve à moins de cet angle de l’axe est ramené exactement dessus. Plus il est grand, plus les petites corrections près de l’axe sont perdues." onchange={(v) => app.editStick('mga', (s) => { s.magnet.angleDeg = v; s.magnet.blendDeg = Math.min(s.magnet.blendDeg, 180 / s.magnet.directions - v); })} />
    <Field label="Transition" value={c.magnet.blendDeg} def={Math.min(d.magnet.blendDeg, 180 / c.magnet.directions - c.magnet.angleDeg)} min={1} max={Math.min(30, 180 / c.magnet.directions - c.magnet.angleDeg)} step={0.1} unit="deg" hint="Évite un à-coup en quittant l’axe." tech="Portion d’angle qui rattrape la direction réelle. Courte, le stick quitte l’axe brusquement ; longue, la sortie est douce mais l’aimant se fait sentir plus loin." onchange={(v) => app.editStick('mgb', (s) => (s.magnet.blendDeg = v))} />
  {/if}
</Section>

<Section id="s-dead" title="Zones mortes" open summary={c.deadzone.mode === 'none' ? 'Aucune' : inner(c.deadzone)}>
  <label class="pick">Mode<select class="select" value={c.deadzone.mode} onchange={(e) => { const m = e.currentTarget.value as DeadzoneMode; app.editStick('dz.mode', (s) => (s.deadzone.mode = m)); }}>
    {#each DEADZONES as m (m.id)}<option value={m.id}>{m.label}</option>{/each}</select></label>
  <p class="dim small">{DEADZONES.find((m) => m.id === c.deadzone.mode)?.hint}.</p>
  <Toggle label="Lier horizontal et vertical" checked={linked} hint={same ? '' : 'Lier donne aux valeurs verticales celles de l’horizontale.'} onchange={relink} />
  <Field label={linked ? 'Intérieure' : 'Intérieure horizontale'} value={c.deadzone.innerX} def={0} min={0} max={0.5} tech="Sous ce seuil, la sortie est nulle. Au-delà, la course restante est étirée depuis zéro : il n’y a pas de saut au bord. Augmenter ce réglage efface plus de drift et supprime autant de course utile." onchange={(v) => dz('X', 'inner', v)} />
  {#if !linked}<Field label="Intérieure verticale" value={c.deadzone.innerY} def={0} min={0} max={0.5} onchange={(v) => dz('Y', 'inner', v)} />{/if}
  <Field label={linked ? 'Extérieure' : 'Extérieure horizontale'} value={c.deadzone.outerX} def={0} min={0} max={0.5} tech="Portion de fin de course ignorée : 100 % est atteint avant la butée. Utile si le stick n’atteint pas 1 dans toutes les directions." onchange={(v) => dz('X', 'outer', v)} />
  {#if !linked}<Field label="Extérieure verticale" value={c.deadzone.outerY} def={0} min={0} max={0.5} onchange={(v) => dz('Y', 'outer', v)} />{/if}
  {#if c.deadzone.mode === 'custom'}<ShapeEditor label="Forme" shape={c.deadzone.custom} def={d.deadzone.custom} only={['circle', 'square', 'roundedSquare', 'octagon', 'diamond', 'superellipse', 'free']} onedit={(k, f) => app.editStick(`dzc.${k}`, (s) => f(s.deadzone.custom))} />{/if}
  <h3 class="sub">Anti-zone morte</h3>
  <p class="dim small">Compense la zone morte interne d’un jeu en démarrant la sortie plus haut.</p>
  <Field label={linked ? 'Valeur' : 'Valeur horizontale'} value={c.antiDeadzone.x} def={0} min={0} max={0.5} tech="Dès que le stick quitte la zone morte, la sortie démarre à cette valeur. Effet de seuil : les très petits mouvements ne sont plus reproductibles. À régler juste sous la zone morte réelle du jeu." onchange={(v) => anti('x', v)} />
  {#if !linked}<Field label="Valeur verticale" value={c.antiDeadzone.y} def={0} min={0} max={0.5} onchange={(v) => anti('y', v)} />{/if}
  <Field label="Rampe" value={c.antiDeadzone.ramp} def={d.antiDeadzone.ramp} min={0} max={0.5} hint="Adoucit le seuil." tech="Portion de course sur laquelle l’anti-zone morte s’installe. À 0 %, le saut est franc." onchange={(v) => app.editStick('ramp', (s) => (s.antiDeadzone.ramp = v))} />
  <Toggle label="Appliquer par axe" checked={c.antiDeadzone.axial} hint="Pour les jeux à zone morte axiale." tech="Chaque axe non nul est remonté séparément. Les directions proches d’un axe s’en écartent davantage." onchange={(v) => app.editStick('adzaxial', (s) => (s.antiDeadzone.axial = v))} />
</Section>

<Section title="Courbe" summary={CURVES.find((k) => k.id === c.curve.kind)?.label ?? ''}>
  <button class="btn" onclick={() => (app.page = 'curves')}><Icon name="curves" />Ouvrir l’éditeur de courbe</button>
</Section>

<Section title="Sensibilité et axes" summary="× {num(c.sensitivity.global, 2)}">
  <Field label="Globale" value={c.sensitivity.global} def={1} min={0.1} max={3} step={0.01} unit="x" tech="Multiplie la sortie après la courbe et la forme. Au-dessus de 1, la butée est atteinte plus tôt et la fin de course sature." onchange={(v) => app.editStick('sg', (s) => (s.sensitivity.global = v))} />
  <Field label="Axe X" value={c.sensitivity.x} def={1} min={0.1} max={3} step={0.01} unit="x" tech="Des valeurs X et Y différentes modifient l’angle de sortie." onchange={(v) => app.editStick('sx', (s) => (s.sensitivity.x = v))} />
  <Field label="Axe Y" value={c.sensitivity.y} def={1} min={0.1} max={3} step={0.01} unit="x" onchange={(v) => app.editStick('sy', (s) => (s.sensitivity.y = v))} />
  <Field label="Rotation" value={c.rotationDeg} def={0} min={-180} max={180} step={0.1} unit="deg" hint="Positive dans le sens inverse des aiguilles." tech="Tourne la position avant les zones mortes. Quelques degrés compensent une prise en main de biais." onchange={(v) => app.editStick('rot', (s) => (s.rotationDeg = v))} />
  <Toggle label="Inverser X" checked={c.invertX} onchange={(v) => app.editStick('ix', (s) => (s.invertX = v))} />
  <Toggle label="Inverser Y" checked={c.invertY} onchange={(v) => app.editStick('iy', (s) => (s.invertY = v))} />
</Section>

<Section title="Limites et saturation" summary={pct(c.saturation, 0)}>
  <Field label="Plafond de chaque axe" value={c.saturation} def={1} min={0.1} max={1} step={0.01} tech="Aucun axe ne dépasse cette valeur en sortie." onchange={(v) => app.editStick('sat', (s) => (s.saturation = v))} />
  <Toggle label="Préserver l’angle à saturation" checked={c.clamp === 'preserveAngle'} hint="Sinon, chaque axe est coupé séparément." tech="Actif : le vecteur entier est réduit, la direction reste exacte. Inactif : seul l’axe trop grand est coupé, la direction glisse vers la diagonale." onchange={(v) => app.editStick('clamp', (s) => (s.clamp = v ? 'preserveAngle' : 'axis'))} />
  <Field label="Droite" value={c.limits.right} def={1} min={0.1} max={1} step={0.01} tech="Valeur maximale de l’axe dans cette direction. Les autres directions ne changent pas." onchange={(v) => app.editStick('lr', (s) => (s.limits.right = v))} />
  <Field label="Haut" value={c.limits.up} def={1} min={0.1} max={1} step={0.01} onchange={(v) => app.editStick('lu', (s) => (s.limits.up = v))} />
  <Field label="Gauche" value={c.limits.left} def={1} min={0.1} max={1} step={0.01} onchange={(v) => app.editStick('ll', (s) => (s.limits.left = v))} />
  <Field label="Bas" value={c.limits.down} def={1} min={0.1} max={1} step={0.01} onchange={(v) => app.editStick('ld', (s) => (s.limits.down = v))} />
</Section>

<Section title="Centre et filtres" summary={c.smoothingMs || c.noise || c.drift.enabled ? 'Filtre actif' : `${signed(c.center.x, 2)} ; ${signed(c.center.y, 2)}`}>
  <Field label="Centre X" value={c.center.x} def={0} min={-0.3} max={0.3} tech="Position de repos mesurée. Elle est soustraite, puis chaque demi-axe est étiré pour que la butée reste à 1. La page Calibration propose cette valeur." onchange={(v) => app.editStick('cx', (s) => (s.center.x = v))} />
  <Field label="Centre Y" value={c.center.y} def={0} min={-0.3} max={0.3} onchange={(v) => app.editStick('cy', (s) => (s.center.y = v))} />
  <Toggle label="Compensation de drift" checked={c.drift.enabled} hint="Suit lentement le centre au repos." tech="Près du centre, l’estimation se rapproche de la position lue avec une constante de temps de 2 s, limitée à ±10 %. Aucune latence. Risque : un petit appui maintenu plusieurs secondes finit par être pris pour du drift, puis donne une légère sortie opposée au relâchement." onchange={(v) => app.editStick('dr', (s) => (s.drift.enabled = v))} />
  {#if c.drift.enabled}<Field label="Fenêtre de drift" value={c.drift.window} def={d.drift.window} min={0.005} max={0.2} onchange={(v) => app.editStick('dw', (s) => (s.drift.window = v))} />{/if}
  <Field label="Filtre de bruit" value={c.noise} def={0} min={0} max={0.05} hint="Désactivé par défaut." tech="Ignore les variations plus petites que ce seuil. Aucune latence, mais la résolution fine diminue d’autant et la sortie avance par petits pas." onchange={(v) => app.editStick('no', (s) => (s.noise = v))} />
  <Field label="Lissage" value={c.smoothingMs} def={0} min={0} max={50} step={0.1} unit="ms" hint="Désactivé par défaut. Ajoute un retard." tech="Filtre passe-bas du premier ordre : 63 % d’un changement est transmis après cette durée. Un mouvement continu est retardé d’autant. À éviter pour un jeu rapide." onchange={(v) => app.editStick('sm', (s) => (s.smoothingMs = v))} />
</Section>

<Section title="Limite d’entrée" summary={shapeLabel(c.limit)}>
  <p class="dim small">Contour physique considéré comme 100 % de course. Le cercle convient à un stick dont la butée est ronde.</p>
  {#if c.output.kind === 'native'}<p class="note"><Icon name="info" /><span>Avec la forme de sortie Native, la course n’est pas étirée jusqu’à 100 %. Avec une courbe linéaire, ce contour change peu la sortie ; avec une autre courbe, il change surtout les diagonales. Pour un stick qui n’atteint plus le bord, réglez la zone morte extérieure ou choisissez une autre forme de sortie.</span></p>{/if}
  <ShapeEditor label="Contour d’entrée" shape={c.limit} def={d.limit} only={['circle', 'native', 'square', 'roundedSquare', 'octagon', 'superellipse', 'hybrid', 'free']} onedit={(k, f) => app.editStick(`limit.${k}`, (s) => f(s.limit))} />
</Section>

<div class="pad row wrap">
  <button class="btn" onclick={() => app.copySide(app.side === 'left' ? 'right' : 'left')}><Icon name="copy" />Copier vers le stick {app.side === 'left' ? 'droit' : 'gauche'}</button>
  <button class="btn ghost" onclick={() => app.editStick('tout', (s) => Object.assign(s, structuredClone(d)))}><Icon name="reset" />Tout remettre au neutre</button>
</div>

<style>
  .pad { padding: 12px 16px 0; }
  .pad.row { padding-bottom: 20px; }
  .pick { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 4px 0; }
  .goals button { width: 100%; display: flex; flex-direction: column; gap: 1px; padding: 7px 8px; border: 0; border-radius: var(--r); background: none; text-align: left; cursor: pointer; transition: background var(--t1); }
  .goals button:hover { background: var(--surface); }
  .sub { margin-top: 14px; padding-top: 12px; border-top: 1px solid var(--line); }
</style>
