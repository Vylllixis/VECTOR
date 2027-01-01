// Captures de la documentation, avec des données de démonstration. Usage : node ui/e2e/captures.mjs <vector.exe> [dossier]
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { launch, sleep } from './app.mjs';

const [exe, out = 'docs/images'] = process.argv.slice(2);
if (!exe) throw new Error('Indiquez le chemin de vector.exe');
const a = await launch(exe, { port: 9355 });
const page = async (name) => {
  await a.click(name);
  await a.ev('document.activeElement?.blur()');
  await sleep(500);
};
/**
 * Attend que le stick simulé entre dans la zone voulue, pour une image parlante et reproductible.
 * Lecture en continu dans la page : une pause entre deux lectures manquait la zone sur une machine lente.
 */
const stick = async (test) => {
  const ok = await a.ev(`const end=Date.now()+30000;while(Date.now()<end){const f=await window.__TAURI_INTERNALS__.invoke('frame',{side:'left',since:0,max:1});const {x,y}=f.raw.left;if(${test})return true;await new Promise(r=>setTimeout(r,1))}return false`);
  if (!ok) throw new Error(`Le stick simulé n’a jamais été lu dans la zone ${test}`);
};
try {
  await a.size(1280, 800, 1.5);
  await a.ready();
  const p = await a.inv('create_profile', { from: 'rl-hybrid-50', name: 'Conduite précise' });
  p.left.magnet = { ...p.left.magnet, enabled: true, angleDeg: 8, blendDeg: 8 };
  p.left.deadzone = { ...p.left.deadzone, mode: 'radial', innerX: 0.05, innerY: 0.05 };
  p.left.curve = { ...p.left.curve, kind: 'points', points: [[0, 0], [0.3, 0.16], [0.65, 0.5], [1, 1]] };
  await a.inv('save_profile', { profile: p });
  const { settings } = await a.inv('boot');
  await a.inv('save_settings', { settings: { ...settings, activeProfile: p.id, pad3d: true } });
  await a.inv('activate', { id: p.id });
  await a.ev('location.reload()').catch(() => {});
  await sleep(1500);
  await a.until('relance', "return document.querySelector('.prof')?.innerText.includes('Conduite')");
  await a.click('Simulation');
  await a.until('signaux', "return [...document.querySelectorAll('select')].some(s=>[...s.options].some(o=>o.value==='rotation'))");
  await a.ev("const e=[...document.querySelectorAll('select')].find(s=>[...s.options].some(o=>o.value==='rotation'));e.value='rotation';e.dispatchEvent(new Event('change',{bubbles:true}))");

  await page('Accueil');
  await a.until('modèle 3D', "return !!document.querySelector('canvas.ready')", 15000);
  await sleep(1200);
  await stick('x>0.6&&y>0.6');
  await a.shot(join(out, 'accueil.png'));
  await page('Stick Lab');
  await sleep(1500);
  await stick('x>0.75&&y>0.4');
  await a.shot(join(out, 'stick-lab.png'));
  await page('Courbes');
  await a.shot(join(out, 'courbes.png'));
  await page('Profils');
  await a.shot(join(out, 'profils.png'));
  await a.ev("[...document.querySelectorAll('.list li.on .acts button')].find(b=>b.innerText.trim()==='Partager').click()");
  await a.until('code', "return !!document.querySelector('dialog .code')?.value");
  await a.ev('document.activeElement?.blur()');
  await sleep(500);
  await a.shot(join(out, 'partager.png'));
  await a.click('Fermer');
  await a.until('fermé', "return !document.querySelector('dialog')");
  await a.ev("[...[...document.querySelectorAll('.list li')].find(l=>l.innerText.includes('Precision')).querySelectorAll('.acts button')].find(b=>b.innerText.trim()==='Comparer').click()");
  await a.until('comparaison', "return !!document.querySelector('dialog .grab')&&document.querySelectorAll('dialog figure path.a').length>=2");
  await a.ev('document.activeElement?.blur()');
  await sleep(500);
  await a.shot(join(out, 'comparer.png'));
  await a.click('Fermer');
  await a.until('fermé', "return !document.querySelector('dialog')");
  // Deux mesures d'exemple : la doc le dit.
  const day = 86400000;
  const e = (ago, x) => ({ at: Date.now() - ago * day, side: 'left', pad: 'Manette d’exemple', center: { x, y: 0 }, noise: 0.004, release: 0.006 });
  writeFileSync(join(a.dir, 'calibrations.json'), JSON.stringify([e(90, 0.01), e(1, 0.04)]));
  await page('Calibration');
  await a.until('suivi', "return document.querySelectorAll('.past tbody tr').length===2");
  await sleep(500);
  await a.shot(join(out, 'suivi.png'));
  await page('Stick Lab');
  await a.click('Vue compacte');
  await a.until('compacte', "return !!document.querySelector('.mini canvas')");
  await a.size(300, 360, 2);
  await a.ev('document.activeElement?.blur()');
  await sleep(900);
  await a.shot(join(out, 'compacte.png'));
  await a.click('Fenêtre complète');
  await a.until('complète', "return !document.querySelector('.mini')");
  await a.size(1280, 800, 1.5);
  await page('Boutons');
  await a.shot(join(out, 'boutons.png'));
  const theme = async (id) => {
    await page('Paramètres');
    await a.ev(`const i=document.querySelector('input[name=theme][value=${id}]');i.click();i.closest('.section').scrollIntoView()`);
    await a.until(id, `return document.documentElement.dataset.theme==='${id}'`);
    await a.ev('document.activeElement?.blur()');
    await sleep(500);
  };
  await theme('violet');
  await a.shot(join(out, 'themes.png'));
  await theme('light');
  await page('Stick Lab');
  await sleep(1500);
  await stick('x>0.75&&y>0.4');
  await a.shot(join(out, 'stick-lab-clair.png'));
} finally {
  await a.close();
  await a.clean();
}
