// Test d'intégration : parcours complet dans la vraie application. Usage : node e2e/run.mjs <vector.exe> [dossier de captures]
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { existsSync, readdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { basename, join } from 'node:path';
import { launch, sleep } from './app.mjs';

const [exe, shots] = process.argv.slice(2);
if (!exe) throw new Error('Indiquez le chemin de vector.exe');
/** Faux GitHub sur cette machine : d'abord la version en cours, puis une plus récente pendant l'essai dédié. */
const github = { tag: 'v0.0.1', file: Buffer.alloc(3 << 20, 7), bad: false, slow: false, asked: [] };
const server = createServer(async (q, r) => {
  github.asked.push(q.url);
  const name = `VECTOR-Setup-${github.tag.slice(1)}.exe`;
  const digest = `sha256:${createHash('sha256').update(github.file).digest('hex')}`;
  if (q.url.endsWith('/releases/latest')) return r.end(JSON.stringify({ tag_name: github.tag, body: '### Ajouté\r\n- **Essai** de `nouveautés` <img src=x>\r\n\r\n## Installer\r\nNon', draft: false, prerelease: false, assets: [{ name, size: github.file.length, digest }] }));
  const body = github.bad ? Buffer.alloc(github.file.length, 8) : github.file;
  r.setHeader('Content-Length', body.length);
  if (!github.slow) return r.end(body);
  for (let i = 0; i < body.length && !r.destroyed; i += 1 << 18) { r.write(body.subarray(i, i + (1 << 18))); await sleep(400); }
  r.end();
});
await new Promise((ok) => server.listen(0, '127.0.0.1', ok));
server.unref();
process.env.VECTOR_MAJ = String(server.address().port);
let a = await launch(exe);
let failed = 0;
const test = async (name, f) => {
  try {
    await f();
    console.log(`ok   ${name}`);
  } catch (e) {
    failed++;
    console.log(`ÉCHEC ${name}\n     ${String(e.message ?? e).split('\n').slice(0, 12).join('\n     ')}`);
  }
};
const shot = async (n) => shots && (await sleep(350), await a.shot(join(shots, `${n}.png`)));
const frame = () => a.inv('frame', { side: 'left', since: 0, max: 50 });
const text = (s) => a.ev(`return document.querySelector(${JSON.stringify(s)})?.innerText ?? ''`);
const select = (sel, v) => a.ev(`const e=document.querySelector(${JSON.stringify(sel)});if(!e)throw new Error('absent');e.value=${JSON.stringify(v)};e.dispatchEvent(new Event('change',{bubbles:true}))`);
/** Vraie frappe clavier, validée par Tab. */
const type = async (label, v) => {
  await a.ev(`const e=document.querySelector('[aria-label=${JSON.stringify(label)}]');e.focus();e.select()`);
  await a.cmd('Input.insertText', { text: v });
  await a.key('Tab', 'Tab');
};
/** Ferme et attend que l'interface l'ait pris en compte : un clic trop tôt rouvrirait un dialogue aussitôt refermé. */
const closeDialog = async () => {
  await a.ev("document.querySelector('dialog').close()");
  await a.until('dialogue fermé', "return !document.querySelector('dialog')");
};
const CTRL = 2;

try {
  await a.ready();
  await test('la fenêtre tient dans l’écran', async () => {
    const w = await a.ev('return [screenX,screenY,outerWidth,outerHeight,screen.availWidth,screen.availHeight]');
    console.log('     fenêtre et écran :', w.join(' '));
    // 10 px : bordures invisibles de Windows.
    assert.ok(w[0] >= -10 && w[1] >= -10 && w[0] + w[2] <= w[4] + 10 && w[1] + w[3] <= w[5] + 10, w.join());
  });
  await a.size(1360, 860);
  await test('démarre en lecture seule, profil Native', async () => {
    assert.equal((await frame()).mode, 'analysis');
    assert.match(await text('.prof'), /Profil actif/);
  });
  await test('refuse la sortie en simulation, ou sans pilote', async () => {
    await a.inv('set_mode', { mode: 'simulation' });
    const sys = await a.inv('system_info');
    if (sys.vigem === 'absent') await assert.rejects(a.inv('set_mode', { mode: 'output' }), /ViGEmBus|Branchez/);
    await a.inv('set_mode', { mode: 'simulation' });
    await a.inv('set_signal', { signal: 'rotation', seed: 1 });
    await a.until('simulation', "return document.querySelector('.dev').innerText.includes('Simulation')");
  });
  await test('un réglage du Stick Lab modifie la sortie calculée', async () => {
    await a.click('Stick Lab');
    await a.until('réglages', "return !!document.querySelector('aside select')");
    await select('aside select', 'square');
    await sleep(2300);
    const f = await a.inv('frame', { side: 'left', since: 0, max: 2000 });
    const max = Math.max(...f.trail.slice(-1500).map((p) => Math.hypot(p[3], p[4])));
    assert.ok(Math.abs(max - Math.SQRT2) < 0.01, `norme maximale ${max}`);
    await shot('lab-carre');
  });
  await test('annuler et rétablir', async () => {
    await a.key('z', 'KeyZ', CTRL);
    await a.until('annulation', "return document.querySelector('aside select').value==='native'");
    await a.key('y', 'KeyY', CTRL);
    await a.until('rétablissement', "return document.querySelector('aside select').value==='square'");
  });
  await test('Native verrouillé : enregistrement sous un nouveau nom', async () => {
    await a.key('s', 'KeyS', CTRL);
    await a.until('dialogue', "return !!document.querySelector('dialog form')");
    await a.click('Enregistrer');
    await a.until('profil actif', "return document.querySelector('.prof select').value==='mon-r-glage'");
    // Le dialogue se ferme juste après : d'ici là, rien ne peut être tapé derrière lui.
    await a.until('dialogue fermé', "return !document.querySelector('dialog')");
    const p = JSON.parse(readFileSync(join(a.dir, 'profils', 'mon-r-glage.json'), 'utf8'));
    assert.equal(p.left.output.kind, 'square');
    assert.equal(p.right.output.kind, 'native');
  });
  await test('saisie exacte et bornée, zones mortes incohérentes refusées', async () => {
    await type('Intérieure, valeur exacte', '12,5');
    await a.until('valeur', "return document.querySelector('[aria-label=\"Intérieure, valeur exacte\"]').value==='12,5'");
    await type('Intérieure, valeur exacte', '999');
    await type('Extérieure, valeur exacte', '50');
    await a.until('erreur', "return document.querySelector('.top .note.error')?.innerText.includes('atteint la limite')");
    assert.equal(await a.ev("return [...document.querySelectorAll('.dirty button')].at(-1).getAttribute('aria-disabled')"), 'true');
    // Le refus bloque tout le profil : il se lit sur toutes les pages, et Ctrl+S dit pourquoi il n'enregistre pas.
    await a.click('Boutons');
    await a.until('page', "return !!document.querySelector('[aria-label=\"A devient\"]')");
    await a.until('refus visible', "return document.querySelector('.top .note.error')?.innerText.includes('atteint la limite')");
    await shot('reglage-refuse');
    await a.key('s', 'KeyS', CTRL);
    await a.until('raison', "return document.querySelector('.toasts').innerText.includes('signalé en rouge')");
    assert.equal((await a.inv('profiles')).find((p) => p.id === 'mon-r-glage').left.deadzone.innerX, 0);
    await a.click('Abandonner les modifications');
    await a.until('retour', "return !document.querySelector('.top .note.error')&&!document.querySelector('.dirty')");
  });
  await test('axes différents : la valeur verticale reste visible après un changement de page', async () => {
    await a.click('Stick Lab');
    await a.until('champ', "return !!document.querySelector('[aria-label=\"Intérieure, valeur exacte\"]')");
    await a.click('Lier horizontal et vertical');
    await a.until('délié', "return !!document.querySelector('[aria-label=\"Intérieure verticale, valeur exacte\"]')");
    await type('Intérieure verticale, valeur exacte', '15');
    await a.click('Courbes');
    await a.until('les deux axes', "return document.querySelector('.page')?.innerText.includes('verticale')");
    await a.click('Stick Lab');
    await a.until('toujours visible', "return document.querySelector('[aria-label=\"Intérieure verticale, valeur exacte\"]')?.value==='15,0'");
    // Passer par la valeur de l'autre axe ne les relie pas.
    await type('Intérieure horizontale, valeur exacte', '15');
    await type('Intérieure horizontale, valeur exacte', '20');
    await a.until('verticale gardée', "return document.querySelector('[aria-label=\"Intérieure horizontale, valeur exacte\"]')?.value==='20,0'&&document.querySelector('[aria-label=\"Intérieure verticale, valeur exacte\"]')?.value==='15,0'");
    await a.click('Abandonner les modifications');
    await a.until('propre', "return !document.querySelector('.dirty')&&!document.querySelector('.toasts .error')");
    await a.click('Lier horizontal et vertical');
    await a.until('relié', "return !!document.querySelector('[aria-label=\"Intérieure, valeur exacte\"]')&&!document.querySelector('.dirty')");
  });
  await test('« Je veux… » mène au bon réglage sans rien changer', async () => {
    const go = (t) => a.ev(`[...document.querySelectorAll('.goals button')].find(b=>b.innerText.includes(${JSON.stringify(t)})).click()`);
    await a.ev("[...document.querySelectorAll('aside summary')].find(s=>s.innerText.includes('Je veux')).click()");
    await a.until('buts', "return document.querySelector('.goals button')?.offsetHeight>0");
    await shot('lab-buts');
    await a.size(1360, 560); // trop bas pour tout montrer : la section doit vraiment défiler
    for (const [want, title] of [['diagonale', 'Forme de sortie'], ['parfaitement droit', 'Aimant d’angle'], ['autre axe', 'Zones mortes']]) {
      await a.ev("document.querySelector('.goals button').scrollIntoView({block:'start'})");
      await a.ev(`[...document.querySelectorAll('aside details')].find(d=>d.innerText.startsWith(${JSON.stringify(title)})).open=false`);
      await go(want);
      assert.deepEqual(await a.ev("const s=document.activeElement,r=s.getBoundingClientRect(),p=s.closest('aside').getBoundingClientRect();return [s.tagName,s.innerText.includes(" + JSON.stringify(title) + "),s.parentElement.open,r.top>=p.top-1&&r.bottom<=p.bottom+1]"), ['SUMMARY', true, true, true]);
    }
    await a.size(1360, 860);
    await go('tremblement');
    await a.until('calibration', "return document.querySelector('h1')?.innerText==='Calibration'");
    await a.click('Stick Lab');
    await a.until('réglages', "return !!document.querySelector('aside summary')");
    await a.ev("[...document.querySelectorAll('aside summary')].find(s=>s.innerText.includes('Je veux')).click()");
    await go('centre');
    await a.until('courbes', "return document.querySelector('h1')?.innerText==='Courbes'");
    await a.click('Stick Lab');
    await a.until('réglages', "return !!document.querySelector('aside select')");
    assert.equal(await a.ev("return !!document.querySelector('.dirty')"), false);
  });
  /** Compare chaque échantillon à ce que son entrée impose : un axe de sortie exactement nul, ou non. */
  const locked = async (expected) => {
    await sleep(400);
    const from = (await a.inv('frame', { side: 'left', since: 0, max: 1 })).t; // rien d'antérieur au réglage
    const end = Date.now() + 20000;
    let t, n;
    // Sur une machine lente, le moteur lit moins souvent : attendre assez d'échantillons des deux sortes.
    do {
      await sleep(500);
      t = (await a.inv('frame', { side: 'left', since: 0, max: 2000 })).trail.filter((p) => p[0] > from);
      n = t.filter((p) => expected(p[1], p[2])).length;
    } while ((n <= 50 || n >= t.length - 50) && Date.now() < end);
    const wrong = t.filter((p) => expected(p[1], p[2]) !== (p[3] === 0 || p[4] === 0));
    const hits = t.filter((p) => expected(p[1], p[2])).length;
    assert.ok(hits > 50 && hits < t.length - 50, `échantillons calés : ${hits} sur ${t.length}`);
    assert.deepEqual(wrong.slice(0, 3), [], `${wrong.length} écarts : ${JSON.stringify(wrong.slice(0, 3))}`);
  };
  /** Hors du test : un échec ne doit pas laisser ses réglages au suivant. */
  const abandon = () => test('réglages d’essai abandonnés', async () => {
    await a.click('Abandonner les modifications');
    await a.until('propre', "return !document.querySelector('.dirty')");
  });
  await test('croix axiale : direction calée jusqu’au bord', async () => {
    await a.ev("const e=[...document.querySelectorAll('aside select')][1];e.value='axial';e.dispatchEvent(new Event('change',{bubbles:true}))");
    await type('Intérieure, valeur exacte', '10');
    await locked((x, y) => Math.min(Math.abs(x), Math.abs(y)) <= 0.1);
    // La légende suit la carte, recalculée après le moteur.
    await a.until('légende', "return document.querySelector('.lab').innerText.includes('Direction calée')");
    await shot('lab-croix');
  });
  await abandon();
  await test('aimant d’angle : 8° autour de chaque axe', async () => {
    await a.click('Caler le stick sur les axes');
    await locked((x, y) => (Math.atan2(Math.min(Math.abs(x), Math.abs(y)), Math.max(Math.abs(x), Math.abs(y))) * 180) / Math.PI <= 8);
    await shot('lab-aimant');
    // Le moteur refuse plus de 30° : aucun curseur ne doit y mener.
    const tops = await a.ev("return [...document.querySelectorAll('#s-magnet input[type=range]')].map(x=>+x.max)");
    assert.ok(tops.length === 2 && tops.every((m) => m <= 30), `maximums : ${tops}`);
  });
  await abandon();
  for (const [label, n] of [['Côte à côte', 'split'], ['Historique', 'historique'], ['Densité', 'densite']]) {
    await test(`affichage ${label}`, async () => { await a.click(label); await sleep(600); await shot(`lab-${n}`); });
  }
  await test('figer n’arrête pas le moteur', async () => {
    await a.click('Superposition');
    await a.click('Figer le graphique');
    const s = (await a.inv('stats')).reads;
    await sleep(300);
    assert.ok((await a.inv('stats')).reads > s + 100);
    await a.click('Figer le graphique');
  });
  await test('forme libre et symétrie', async () => {
    await select('aside select', 'free');
    await a.until('éditeur', "return document.querySelectorAll('aside circle.h').length===16");
    await a.ev("const h=document.querySelectorAll('aside circle.h')[2];h.focus();for(let i=0;i<4;i++){h.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',shiftKey:true,bubbles:true}));await new Promise(r=>setTimeout(r,40))}");
    await a.until('rayon', "return document.querySelectorAll('aside circle.h')[2].getAttribute('aria-valuenow')==='0.8'");
    const v = await a.ev("return [...document.querySelectorAll('aside circle.h')].map(c=>c.getAttribute('aria-valuenow'))");
    for (const i of [2, 6, 10, 14]) assert.equal(v[i], '0.8');
    // Un seul arrêt de tabulation ; gauche passe au point suivant, que règle le champ exact.
    await a.key('ArrowLeft', 'ArrowLeft');
    await a.until('point suivant', "const h=[...document.querySelectorAll('aside circle.h')];return h.indexOf(document.activeElement)===3&&h.filter(c=>c.getAttribute('tabindex')==='0').length===1&&!!document.querySelector('[aria-label=\"Rayon à 67,5°, valeur exacte\"]')");
    await shot('lab-libre');
  });
  await test('éditeur de courbe : points, clavier, suppression', async () => {
    await a.click('Courbes');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Courbes'");
    await select('.side select', 'points');
    await a.until('points', "return document.querySelectorAll('circle.pt').length===3");
    await a.click('Ajouter un point');
    await a.until('ajout', "return document.querySelectorAll('circle.pt').length===4");
    // Une frappe s'annule avec Échap, une valeur trop grande est ramenée à la limite.
    const cell = '[aria-label="Point 2, sortie"]';
    const was = await a.ev(`return document.querySelector('${cell}').value`);
    await a.ev(`const e=document.querySelector('${cell}');e.focus();e.select()`);
    await a.cmd('Input.insertText', { text: '0,9' });
    await a.key('Escape', 'Escape');
    await a.until('frappe annulée', `return document.querySelector('${cell}').value==='${was}'`);
    await type('Point 2, sortie', '7');
    await a.until('ramenée', `return document.querySelector('${cell}').value==='1,000'`);
    // Validée, puis annulée depuis le champ lui-même.
    await a.ev(`document.querySelector('${cell}').focus()`);
    await a.key('z', 'KeyZ', CTRL);
    await a.until('annulée', `return document.querySelector('${cell}').value==='${was}'`);
    await type('Point 2, sortie', '0,05');
    await a.until('saisie appliquée', "return document.querySelectorAll('circle.pt')[1].getAttribute('aria-valuenow')==='0.05'");
    await a.ev("const p=document.querySelectorAll('circle.pt')[2];p.focus();p.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowUp',shiftKey:true,bubbles:true}))");
    await a.until('déplacement', "return document.querySelectorAll('circle.pt')[2].getAttribute('aria-valuenow')==='0.55'");
    await shot('courbe-points');
    await a.click('Supprimer le point 2');
    await a.until('suppression', "return document.querySelectorAll('circle.pt').length===3");
  });
  await test('gâchettes et remappage', async () => {
    await a.click('Gâchettes');
    await a.until('page', "return !!document.querySelector('.bars')");
    // Aucun curseur ne mène à une valeur refusée.
    const slide = (l, v) => a.ev(`const r=[...document.querySelectorAll('.field')].find(f=>f.innerText.startsWith('${l}')).querySelector('input[type=range]');r.value='${v}';r.dispatchEvent(new Event('input',{bubbles:true}));return +r.value`);
    const reads = (l, v) => a.until(`${l} à ${v}`, `return document.querySelector('[aria-label="${l}, valeur exacte"]').value==='${v}'`);
    assert.equal(await slide('Sortie minimale', 1), 0.995);
    await reads('Sortie minimale', '99,5');
    // La pleine course reste accessible au curseur, quelle que soit la sortie minimale.
    await type('Sortie minimale, valeur exacte', '0,3');
    await slide('Sortie maximale', 0.5);
    await reads('Sortie maximale', '50,0');
    await slide('Sortie maximale', 1);
    await reads('Sortie maximale', '100,0');
    await type('Sortie minimale, valeur exacte', '0');
    await type('Zone morte haute, valeur exacte', '40');
    await type('Zone morte basse, valeur exacte', '90');
    await reads('Zone morte basse', '55,0');
    await sleep(300);
    assert.equal(await a.ev("return document.querySelector('.top .note.error')?.innerText??''"), '');
    await type('Zone morte basse, valeur exacte', '0');
    await type('Zone morte haute, valeur exacte', '0');
    // Le signal de test bouge sans cesse : la mesure le refuse, sans rien changer.
    await a.click('Régler sur ma gâchette');
    await a.until('refus', "return /bouge|est enfoncée/.test(document.querySelector('.cols [role=status]').innerText)");
    await reads('Zone morte haute', '0,0');
    // Gâchette raccourcie par une butée, jouée à la place du moteur : 2 % au repos, 45 % à fond.
    await a.ev("const real=window.fetch,t0=performance.now();window.realFetch=real;window.fetch=async(u,...r)=>{const got=await real.call(window,u,...r);if(!String(u).endsWith('/frame')||!got.ok)return got;const f=await got.json();f.raw.lt=performance.now()-t0<4000?0.02:0.45;return new Response(JSON.stringify(f),{status:got.status,headers:got.headers})}");
    await a.until('gâchette simulée', "return /^2\\s*%/.test(document.querySelector('.bars .mono').innerText)");
    await a.click('Régler sur ma gâchette');
    await shot('gachette-mesure');
    await a.until('mesurée', "return /course réelle, de 2\\s%\\sà 45\\s%/.test(document.querySelector('.toasts').innerText)", 12000);
    await a.ev('window.fetch=window.realFetch;delete window.realFetch');
    await reads('Zone morte basse', '3,0');
    await reads('Zone morte haute', '55,5');
    await type('Zone morte basse, valeur exacte', '0');
    await type('Zone morte haute, valeur exacte', '0');
    await a.click('Mode numérique');
    await a.until('ignorées', "return document.querySelector('[aria-label=\"Zone morte basse, valeur exacte\"]').disabled");
    await a.until('seuil', "return !!document.querySelector('[aria-label=\"Seuil, valeur exacte\"]')");
    await a.click('Boutons');
    await a.until('page', "return !!document.querySelector('[aria-label=\"A devient\"]')");
    assert.match(await text('.page'), /viennent du signal de test/);
    await select('[aria-label="A devient"]', '1');
    await a.until('avertissement', "return document.querySelector('.note.warn')?.innerText.includes('Plus aucun bouton')");
    // Le signal de test appuie sur les boutons l'un après l'autre.
    await a.until('appuis', "return [...document.querySelectorAll('tbody td.mono')].some(c=>Number(c.innerText)>0)", 15000);
    assert.ok((await a.inv('presses')).every((k) => k.quick === 0), 'aucun rebond dans le signal de test');
    await shot('boutons');
  });
  await test('enregistrement, historique et comparaison', async () => {
    await a.key('s', 'KeyS', CTRL);
    await a.until('enregistré', "return !document.querySelector('.dirty')");
    assert.equal(readdirSync(join(a.dir, 'historique', 'mon-r-glage')).length >= 1, true);
    await a.click('Profils');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Profils'");
    await a.ev("[...[...document.querySelectorAll('.list li')].find(l=>l.innerText.includes('Precision')).querySelectorAll('.acts button')].find(b=>b.innerText.trim()==='Comparer').click()");
    await a.until('comparaison', "return document.querySelectorAll('dialog tbody tr').length>3");
    // Une seule partie reprise, puis annulée.
    await shot('reprendre');
    const grab = "[...document.querySelectorAll('dialog .grab button')].find(b=>b.innerText==='Boutons')";
    await a.ev(`${grab}.click()`);
    await a.until('repris', `return !${grab}&&!!document.querySelector('.dirty')&&![...document.querySelectorAll('dialog tbody td')].some(t=>t.innerText.startsWith('Bouton '))`);
    await closeDialog();
    await a.key('z', 'KeyZ', CTRL);
    await a.until('reprise annulée', "return !document.querySelector('.dirty')");
    await a.ev("[...[...document.querySelectorAll('.list li')].find(l=>l.innerText.includes('Precision')).querySelectorAll('.acts button')].find(b=>b.innerText.trim()==='Comparer').click()");
    await a.until('comparaison', "return document.querySelectorAll('dialog tbody tr').length>3");
    // Les deux contours sont tracés, et diffèrent : forme libre à 0,8 en diagonale contre le rond de Precision.
    await a.until('dessins', "return document.querySelectorAll('dialog figure path.a').length>=2");
    assert.equal(await a.ev("const f=document.querySelector('dialog figure');return f.querySelector('path.a').getAttribute('d')!==f.querySelector('path.b').getAttribute('d')"), true);
    assert.match(await text('dialog figure'), /0,57 ; 0,57 actuellement, 0,71 ; 0,71 pour « Precision »/);
    await shot('profils-comparaison');
    await closeDialog();
    // Une version de l'historique montre ce qu'elle changerait, sans rien restaurer.
    const mine = "[...document.querySelectorAll('.list li')].find(l=>l.innerText.includes('Mon réglage'))";
    await a.ev(`[...${mine}.querySelectorAll('.acts button')].find(b=>b.innerText.trim()==='Historique').click()`);
    await a.until('versions', "return !!document.querySelector('.revs')");
    await a.click(await a.ev("return document.querySelector('.revs [aria-expanded]').getAttribute('aria-label')"));
    await a.until('différences', "return document.querySelectorAll('.revs tbody tr').length>0");
    await a.until('dessins', "return document.querySelectorAll('.revs figure path.a').length>=2");
    await shot('profils-historique');
    await closeDialog();
    assert.equal(await a.ev("return !!document.querySelector('.dirty')"), false);
  });
  await test('avant, après : la version enregistrée se réécoute sans perdre les réglages', async () => {
    await a.click('Stick Lab');
    await a.until('champ', "return !!document.querySelector('[aria-label=\"Intérieure, valeur exacte\"]')");
    const before = await a.ev("return document.querySelector('[aria-label=\"Intérieure, valeur exacte\"]').value");
    assert.equal(await a.ev("return document.body.innerText.includes('vos réglages')"), false);
    // Le moteur doit vraiment jouer chaque version : forme libre enregistrée (1 au plus), carré en cours (coins à 1,41).
    await a.inv('set_signal', { signal: 'rotation', seed: 1 });
    const reach = async () => {
      await sleep(300);
      const from = (await a.inv('frame', { side: 'left', since: 0, max: 1 })).t;
      await sleep(2300);
      const t = (await a.inv('frame', { side: 'left', since: 0, max: 2000 })).trail.filter((p) => p[0] > from);
      assert.ok(t.length > 50, `${t.length} échantillons`);
      return Math.max(...t.map((p) => Math.hypot(p[3], p[4])));
    };
    await select('aside select', 'square');
    const ab = "[...document.querySelectorAll('.lab .btn[aria-pressed]')].find(b=>/^(Avant|Après)/.test(b.innerText))";
    await a.until('bouton', `return ${ab}?.innerText.startsWith('Après')`);
    // Le bouton apparaît sans faire bouger le graphique : la barre reste sur une ligne.
    assert.ok((await a.ev("return document.querySelector('.lab .bar').offsetHeight")) < 70, 'barre sur deux lignes');
    await a.ev(`${ab}.click()`);
    await a.until('avant', `return ${ab}.innerText.startsWith('Avant')`);
    const old = await reach();
    assert.ok(old < 1.05, `version enregistrée : ${old}`);
    // La vue compacte remplace la page sans changer ce que joue le moteur.
    await a.click('Vue compacte');
    await a.until('compacte', "return document.querySelector('.mini')?.innerText.includes('Avant modification')");
    const mini = await reach();
    assert.ok(mini < 1.05, `vue compacte : ${mini}`);
    await a.click('Fenêtre complète');
    await a.until('toujours avant', `return ${ab}?.innerText.startsWith('Avant')`);
    await shot('lab-avant');
    await a.ev(`${ab}.click()`);
    await a.until('après', `return ${ab}.innerText.startsWith('Après')&&document.querySelector('aside select').value==='square'`);
    const mine = await reach();
    assert.ok(mine > 1.2, `réglages en cours : ${mine}`);
    // Quitter la page pendant l'écoute rend la main aux réglages en cours.
    await a.ev(`${ab}.click()`);
    await a.until('avant', `return ${ab}.innerText.startsWith('Avant')`);
    await a.click('Courbes');
    await a.until('légende', "return document.querySelector('.page')?.innerText.includes('version enregistrée')");
    const away = await reach();
    assert.ok(away > 1.2, `hors du Stick Lab : ${away}`);
    await a.click('Stick Lab');
    await a.until('retour', `return ${ab}?.innerText.startsWith('Après')`);
    await a.ev(`${ab}.click()`);
    await a.until('avant', `return ${ab}.innerText.startsWith('Avant')`);
    // Un nouveau réglage pendant l'écoute de l'ancienne version reprend la main.
    await type('Intérieure, valeur exacte', '31');
    await a.until('après', `return ${ab}.innerText.startsWith('Après')`);
    await a.ev(`${ab}.click()`);
    await a.until('avant', `return ${ab}.innerText.startsWith('Avant')`);
    await a.click('Abandonner les modifications');
    await a.until('bouton retiré', `return !${ab}&&document.querySelector('[aria-label="Intérieure, valeur exacte"]').value==='${before}'`);
    await a.click('Profils');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Profils'");
  });
  await test('écoute du profil B, puis retour au brouillon', async () => {
    await a.inv('boot');
    await a.ev("[...[...document.querySelectorAll('.list li')].find(l=>l.innerText.includes('Precision')).querySelectorAll('.acts button')].find(b=>b.innerText.trim()==='Essayer en B').click()");
    await a.until('profil B', "return document.querySelector('.list').innerText.includes('Profil B')");
    await a.click('Stick Lab');
    const ab = "[...document.querySelectorAll('.lab .btn[aria-pressed]')].find(b=>/^[AB]\\s*(Mon|Precision)/.test(b.innerText))";
    await a.until('bouton A/B', `return !!${ab}`);
    await a.ev(`${ab}.click()`);
    await a.until('écoute de B', `return ${ab}.innerText.startsWith('B')`);
    await a.click('Profils');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Profils'");
    await a.ev("[...[...document.querySelectorAll('.list li')].find(l=>l.innerText.includes('Precision')).querySelectorAll('.acts button')].find(b=>b.innerText.trim()==='Essayer en B').click()");
    await a.until('profil B retiré', "return !document.querySelector('.list').innerText.includes('Profil B')");
  });
  await test('restaurer un autre profil garde le brouillon', async () => {
    await a.click('Gâchettes');
    await a.until('page', "return !!document.querySelector('.bars')");
    await type('Seuil, valeur exacte', '40');
    await a.until('modifié', "return !!document.querySelector('.dirty')");
    await a.click('Profils');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Profils'");
    await a.ev("[...[...document.querySelectorAll('.list li')].find(l=>l.innerText.includes('Precision')).querySelectorAll('.acts button')].find(b=>b.innerText.trim()==='Historique').click()");
    await a.until('historique', "return document.querySelector('dialog')?.innerText.includes('Revenir à la version fournie')");
    await a.click('Revenir à la version fournie');
    await a.until('fermé', "return !document.querySelector('dialog')");
    await sleep(200);
    assert.equal(await a.ev("return !!document.querySelector('.dirty')"), true);
  });
  await test('fermeture avec brouillon : confirmation, puis rester', async () => {
    a.askClose();
    await a.until('confirmation', "return document.querySelector('dialog')?.innerText.includes('Quitter sans enregistrer')");
    // Alt+F4 puis Entrée par réflexe : le choix sans perte a le focus.
    assert.equal(await a.ev('return document.activeElement.textContent.trim()'), 'Rester dans VECTOR');
    await a.key('Enter', 'Enter');
    await a.until('fermé', "return !document.querySelector('dialog')");
    await a.click('Abandonner les modifications');
    await a.until('propre', "return !document.querySelector('.dirty')");
  });
  await test('valeur tapée sans être validée : fermer la signale', async () => {
    await a.click('Stick Lab');
    const inner = '[aria-label="Intérieure, valeur exacte"]';
    await a.until('champ', `return !!document.querySelector('${inner}')`);
    const before = await a.ev(`return document.querySelector('${inner}').value`);
    await a.ev(`const e=document.querySelector('${inner}');e.focus();e.select()`);
    await a.cmd('Input.insertText', { text: '21' });
    await sleep(300);
    a.askClose();
    await a.until('confirmation', "return document.querySelector('dialog')?.innerText.includes('Quitter sans enregistrer')");
    await a.click('Rester dans VECTOR');
    await a.until('fermé', "return !document.querySelector('dialog')");
    if (await a.ev("return !!document.querySelector('.dirty')")) await a.click('Abandonner les modifications');
    await a.until('valeur rendue', `return document.querySelector('${inner}').value==='${before}'&&!document.querySelector('.dirty')`);
  });
  await test('programme associé : l’interface suit le moteur, une frappe en cours l’en empêche', async () => {
    const s = (await a.inv('boot')).settings;
    const mine = s.activeProfile;
    const rules = (on) => a.inv('save_settings', { settings: { ...s, autoProfiles: on, rules: on ? [{ exe: basename(exe), profile: 'native' }] : [] } });
    await rules(true);
    await a.until('sortie inactive rappelée', "return document.querySelector('.toasts').innerText.includes('ne reçoit pas ces réglages')", 15000);
    await a.until('profil suivi', "return document.querySelector('.prof select').value==='native'", 15000);
    assert.equal((await a.inv('boot')).settings.activeProfile, 'native');
    await rules(false);
    await sleep(3000); // le fil d'arrière-plan oublie le programme
    await select('.prof select', mine);
    await a.until('retour', `return (await window.__TAURI_INTERNALS__.invoke('boot')).settings.activeProfile==='${mine}'`);
    await sleep(300);
    const inner = '[aria-label="Intérieure, valeur exacte"]';
    await a.ev(`const e=document.querySelector('${inner}');e.focus();e.select()`);
    await a.cmd('Input.insertText', { text: '21' });
    await sleep(300);
    await rules(true);
    await a.until('refus expliqué', "return document.querySelector('.toasts').innerText.includes('profil inchangé')", 15000);
    assert.equal((await a.inv('boot')).settings.activeProfile, mine);
    await rules(false);
    await a.key('Escape', 'Escape');
    await a.until('frappe annulée', `return document.querySelector('${inner}').value!=='21'&&!document.querySelector('.dirty')`);
  });
  await test('double validation : un seul profil créé, une seule règle supprimée', async () => {
    await a.click('Profils');
    await a.until('liste', "return !!document.querySelector('.list li')");
    const count = async () => (await a.inv('boot')).profiles.length;
    const before = await count();
    await a.ev("[...document.querySelectorAll('.list li:first-child .acts button')].find(b=>b.innerText.trim()==='Dupliquer').click()");
    await a.until('dialogue', "return !!document.querySelector('dialog form')");
    await a.ev("const f=document.querySelector('dialog form');f.requestSubmit();f.requestSubmit()");
    await a.until('fermé', "return !document.querySelector('dialog')");
    await sleep(400);
    const list = (await a.inv('boot')).profiles;
    assert.equal(list.length, before + 1);
    // Programme ouvert, proposé dans le champ. VECTOR ne se propose pas lui-même.
    const pad = spawn('notepad.exe', { stdio: 'ignore' });
    try {
      await a.until('programme proposé', "document.querySelector('[list=programmes]').dispatchEvent(new Event('pointerenter'));await new Promise(r=>setTimeout(r,300));return [...document.querySelectorAll('#programmes option')].some(o=>/^notepad\\.exe$/i.test(o.value))", 15000);
      assert.ok(!(await a.inv('programs')).some((x) => /^(vector|explorer)\.exe$/i.test(x)));
    } finally {
      pad.kill();
    }
    for (const x of ['un.exe', 'deux.exe']) {
      await a.ev(`const e=document.querySelector('[aria-label="Nom de l’exécutable"]');e.value='${x}';e.dispatchEvent(new Event('input',{bubbles:true}));e.form.requestSubmit();e.form.requestSubmit()`);
      await a.until(x, `return !!document.querySelector('[aria-label="Supprimer la règle ${x}"]')`);
    }
    // Autre profil pour un programme : la règle garde sa place, et reste seule.
    await select('[aria-label="Profil pour un.exe"]', 'mon-r-glage');
    await a.until('règle changée', "return document.querySelector('.toasts').innerText.includes('un.exe activera')");
    assert.deepEqual((await a.inv('boot')).settings.rules.map((r) => [r.exe, r.profile]), [['un.exe', 'mon-r-glage'], ['deux.exe', 'native']]);
    await a.ev("const b=()=>document.querySelector('.rule button');b().click();await new Promise(r=>setTimeout(r,250));b().click()");
    await sleep(400);
    assert.deepEqual((await a.inv('boot')).settings.rules.map((r) => r.exe), ['deux.exe']);
    await sleep(400);
    await a.ev("document.querySelector('.rule button').click()");
    await a.until('règles vides', "return !document.querySelector('.rule')");
    // Le double créé pour l'essai est retiré par le même chemin que la personne.
    await a.ev(`document.querySelector('.list [aria-label="Supprimer Native (copie)"]').click()`);
    await a.until('dialogue', "return !!document.querySelector('dialog form')");
    await a.ev("document.querySelector('dialog form').requestSubmit()");
    await a.until('fermé', "return !document.querySelector('dialog')");
    await sleep(300);
    assert.equal(await count(), before);
  });
  await test('import refusé si invalide, export relisible', async () => {
    await assert.rejects(a.inv('import_profile', { text: '{"schema":1,"id":"x"}' }), /Profil invalide/);
    await assert.rejects(a.inv('import_profile', { text: '{"schema":99}' }), /Version/);
    const rel = await a.inv('export_profile', { id: 'mon-r-glage' });
    const p = await a.inv('import_profile', { text: readFileSync(join(a.dir, rel), 'utf8') });
    assert.equal(p.id, 'mon-r-glage-2');
  });
  await test('vue compacte : petite, devant, puis fenêtre complète retrouvée', async () => {
    // Ce que Windows voit vraiment : taille de la fenêtre et style « toujours devant » (0x8).
    const real = () => JSON.parse(execFileSync('powershell', ['-NoProfile', '-Command', "$k=Add-Type -PassThru -Name W -MemberDefinition '[DllImport(\"user32.dll\",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c,string t);[DllImport(\"user32.dll\")] public static extern int GetWindowLong(IntPtr h,int i);[DllImport(\"user32.dll\")] public static extern bool GetWindowRect(IntPtr h,int[] r);';$h=$k::FindWindow('VectorFenetre',[NullString]::Value);$r=New-Object int[] 4;[void]$k::GetWindowRect($h,$r);ConvertTo-Json @{w=$r[2]-$r[0];h=$r[3]-$r[1];x=$r[0];y=$r[1];top=[bool]($k::GetWindowLong($h,-20) -band 8)}"], { encoding: 'utf8' }));
    await a.click('Stick Lab');
    await a.until('bouton', "return !!document.querySelector('[aria-label=\"Vue compacte\"]')");
    const before = real();
    await a.click('Grille polaire');
    assert.equal(before.top, false);
    await a.click('Vue compacte');
    await a.until('compacte', "return !!document.querySelector('.mini canvas')");
    const small = real();
    assert.ok(small.top && small.w < 500 && small.w < before.w, JSON.stringify(small));
    await a.size(300, 360);
    await shot('compacte');
    // Les gâchettes du signal de test montent puis descendent.
    await a.until('gâchette', "return [...document.querySelectorAll('.mini .bars .mono')].some(x=>parseInt(x.innerText)>0)", 15000);
    // Le signal de test appuie sur un bouton après l'autre.
    await a.ev('window.held=new Set()');
    await a.until('boutons', "const s=document.querySelector('.mini .held');s.querySelectorAll('span').forEach(x=>window.held.add(x.innerText));return window.held.size>=3&&s.clientHeight===22", 15000);
    assert.equal(await a.ev('return document.documentElement.scrollWidth<=innerWidth'), true);
    await a.click('Voir le stick droit');
    await a.until('autre stick', "return document.querySelector('.mini .btn').innerText==='Stick droit'");
    await a.click('Voir le stick gauche');
    // Un changement de page invisible surprendrait au retour.
    await a.key('3', 'Digit3', CTRL);
    // Déplacée et agrandie comme à la souris, elle revient là la fois suivante.
    execFileSync('powershell', ['-NoProfile', '-Command', "$k=Add-Type -PassThru -Name V -MemberDefinition '[DllImport(\"user32.dll\",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c,string t);[DllImport(\"user32.dll\")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int l,bool r);';[void]$k::MoveWindow($k::FindWindow('VectorFenetre',[NullString]::Value),60,80,380,460,$true)"]);
    const moved = real();
    assert.deepEqual([moved.x, moved.y, moved.w, moved.h], [60, 80, 380, 460]);
    const full = async () => {
      await a.click('Fenêtre complète');
      await a.until('complète', "return !document.querySelector('.mini')&&!!document.querySelector('nav')");
      await a.size(1360, 860);
      assert.deepEqual(real(), before);
    };
    await full();
    await a.click('Vue compacte');
    await a.until('compacte', "return !!document.querySelector('.mini canvas')");
    assert.deepEqual(real(), moved);
    await full();
    // Le bouton de la sortie ramène la fenêtre complète et ouvre ses prérequis, sans rien activer.
    await a.click('Vue compacte');
    await a.until('compacte', "return !!document.querySelector('.mini canvas')");
    await a.click('Sortie inactive : ouvrir sa fenêtre');
    await a.until('fenêtre de la sortie', "return !document.querySelector('.mini')&&document.querySelector('dialog')?.innerText.includes('Sortie vers les jeux')&&document.querySelector('dialog .btn.primary').disabled");
    await a.size(1360, 860);
    assert.deepEqual(real(), before);
    await closeDialog();
    assert.equal(await a.ev("return document.querySelector('[aria-label=\"Grille polaire\"]')?.getAttribute('aria-pressed')"), 'true', 'affichage retrouvé');
    await a.until('focus', 'return document.activeElement!==document.body');
    await a.click('Grille polaire');
  });
  await test('tout sauvegarder, puis retrouver un profil supprimé', async () => {
    await a.click('Profils');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Profils'");
    const lost = await a.inv('create_profile', { from: 'mon-r-glage', name: 'Perdu' });
    await a.click('Tout sauvegarder');
    await a.until('sauvegardé', "return document.querySelector('.toasts').innerText.includes('sauvegarde.json')");
    await a.inv('delete_profile', { id: lost.id });
    const before = (await a.inv('profiles')).length;
    const saved = readFileSync(join(a.dir, 'exports', 'sauvegarde.json'), 'utf8');
    const give = async (said) => {
      await a.click('Importer un profil');
      await a.until('import', "return !!document.querySelector('dialog input[type=file]')");
      await a.ev(`const d=new DataTransfer();d.items.add(new File([${JSON.stringify(saved)}],'sauvegarde.json'));const f=document.querySelector('input[type=file]');f.files=d.files;f.dispatchEvent(new Event('change',{bubbles:true}))`);
      await a.until('repris', `return !document.querySelector('dialog')&&document.querySelector('.toasts').innerText.includes(${JSON.stringify(said)})`);
    };
    await give('1 profil ajouté');
    assert.equal((await a.inv('profiles')).length, before + 1);
    await shot('profils-sauvegarde');
    await give('sont déjà là');
    assert.equal((await a.inv('profiles')).length, before + 1);
    await a.inv('delete_profile', { id: (await a.inv('profiles')).find((x) => x.name === 'Perdu').id });
  });
  await test('partage : note, centre d’une autre manette, export incomplet signalé', async () => {
    await a.click('Profils');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Profils'");
    const own = (await a.inv('profiles')).find((x) => x.id === 'mon-r-glage-2');
    const text = JSON.stringify({ ...own, name: 'Ami', description: 'Pour les aériens', left: { ...own.left, center: { x: 0.04, y: 0.03 } } });
    // Vrai chemin : le fichier passe par le champ de la page.
    const give = async () => {
      await a.click('Importer un profil');
      await a.until('import', "return !!document.querySelector('dialog input[type=file]')");
      await a.ev(`const d=new DataTransfer();d.items.add(new File([${JSON.stringify(text)}],'ami.vector.json'));const f=document.querySelector('input[type=file]');f.files=d.files;f.dispatchEvent(new Event('change',{bubbles:true}))`);
    };
    const friends = async () => (await a.inv('profiles')).filter((x) => x.name.startsWith('Ami'));
    await give();
    await a.until('question', "return document.querySelector('dialog')?.innerText.includes('5,0')");
    await shot('profils-centre');
    await a.click('Non, remettre à zéro');
    await a.until('fermé', "return !document.querySelector('dialog')");
    const [first] = await friends();
    assert.deepEqual(first.left.center, { x: 0, y: 0 });
    assert.equal(first.left.output.kind, own.left.output.kind);
    assert.equal(first.description, 'Pour les aériens');
    await give();
    await a.until('question', "return document.querySelector('dialog')?.innerText.includes('5,0')");
    await a.click('Oui, garder ce centre');
    await a.until('fermé', "return !document.querySelector('dialog')");
    assert.equal((await friends()).filter((x) => x.left.center.x === 0.04).length, 1);
    // Note modifiée, puis relue dans le fichier exporté.
    const row = (n) => `[...[...document.querySelectorAll('.list li')].find(l=>l.querySelector('b').innerText===${JSON.stringify('Ami')}).querySelectorAll('.acts button')].find(b=>b.innerText.trim()===${JSON.stringify(n)})`;
    await a.ev(`${row('Nom et note')}.click()`);
    await a.until('note', "return document.querySelector('dialog textarea')?.value==='Pour les aériens'");
    await a.ev("const t=document.querySelector('dialog textarea');t.value='Essai 2';t.dispatchEvent(new Event('input',{bubbles:true}))");
    await a.ev("document.querySelector('dialog form').requestSubmit()");
    await a.until('liste', "return !document.querySelector('dialog')&&document.querySelector('.list').innerText.includes('Essai 2')");
    assert.equal(JSON.parse(readFileSync(join(a.dir, await a.inv('export_profile', { id: first.id })), 'utf8')).description, 'Essai 2');
    // Supprimés par la page : sa liste doit rester juste pour les tests suivants.
    assert.deepEqual((await friends()).map((x) => x.name).sort(), ['Ami', 'Ami (2)']);
    const remove = async (n) => {
      await a.click(`Supprimer ${n}`);
      await a.until('confirmation', "return !!document.querySelector('dialog form')");
      await a.ev("document.querySelector('dialog form').requestSubmit()");
      await a.until('supprimé', `return !document.querySelector('dialog')&&[...document.querySelectorAll('.list li b')].every(b=>b.innerText!==${JSON.stringify(n)})`);
    };
    await remove('Ami (2)');
    await remove('Ami');
    // Repris depuis la liste des profils supprimés, puis supprimé de nouveau.
    await a.ev("document.querySelector('.gone summary').click()");
    await a.until('corbeille', "return document.querySelector('.gone').open&&[...document.querySelectorAll('.gone b')].some(b=>b.innerText==='Ami')");
    await shot('profils-supprimes');
    await a.ev("[...document.querySelectorAll('.gone li')].find(l=>l.querySelector('b').innerText==='Ami').querySelector('button').click()");
    await a.until('revenu', "return [...document.querySelectorAll('.list li b')].some(b=>b.innerText==='Ami')&&![...document.querySelectorAll('.gone b')].some(b=>b.innerText==='Ami')&&document.activeElement!==document.body");
    assert.equal((await friends())[0].description, 'Essai 2');
    await remove('Ami');
  });
  await test('export pendant un réglage : laissé de côté, et dit', async () => {
    await a.click('Stick Lab');
    await a.until('champ', "return !!document.querySelector('[aria-label=\"Intérieure, valeur exacte\"]')");
    await type('Intérieure, valeur exacte', '33');
    await a.until('modifié', "return !!document.querySelector('.dirty')");
    await a.click('Profils');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Profils'");
    await a.ev("[...document.querySelectorAll('.list li.on .acts button')].find(b=>b.innerText.trim()==='Partager').click()");
    await a.until('partage', "return !!document.querySelector('dialog .code')?.value.startsWith('VECTOR1.')");
    await a.click('Créer un fichier');
    await a.until('avertissement', "return document.querySelector('.toasts').innerText.includes('sans vos modifications en cours')||document.querySelector('dialog').innerText.includes('sans vos modifications en cours')");
    await a.until('fichier', "return document.querySelector('dialog [role=status]').innerText.startsWith('Fichier créé')");
    await closeDialog();
  });
  await abandon();
  await test('partage par code : copié, collé dans un message, et refusé s’il est abîmé', async () => {
    const list = async () => (await a.inv('profiles')).map((p) => p.id);
    const before = await list();
    await a.ev("[...document.querySelectorAll('.list li.on .acts button')].find(b=>b.innerText.trim()==='Partager').click()");
    await a.until('code', "return !!document.querySelector('dialog .code')?.value.startsWith('VECTOR1.')");
    const code = await a.ev("return document.querySelector('dialog .code').value");
    console.log(`     code de ${code.length} caractères`);
    assert.ok(code.length < 2000, 'trop long pour un message');
    // Une vraie touche : le presse-papiers n'obéit qu'à un geste de la personne.
    await a.ev("[...document.querySelectorAll('dialog button')].find(b=>b.innerText==='Copier le code').focus()");
    await a.key('Enter', 'Enter');
    await a.until('copié', "return document.querySelector('dialog').innerText.includes('Code copié.')");
    const clip = execFileSync('powershell', ['-NoProfile', '-Command', 'Get-Clipboard -Raw'], { encoding: 'utf8' }).trim();
    assert.equal(clip, code);
    await shot('partager');
    await closeDialog();
    const paste = async (t) => {
      await a.ev(`const e=document.querySelector('dialog .code');e.value=${JSON.stringify(t)};e.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('dialog form').requestSubmit()`);
    };
    await a.click('Importer un profil');
    await a.until('import', "return !!document.querySelector('dialog form .code')");
    await paste(code.slice(0, -8));
    await a.until('refus', "return document.querySelector('dialog').innerText.includes('incomplet ou abîmé')");
    assert.deepEqual(await list(), before);
    await shot('importer');
    await paste(`Essaie mon réglage : ${code}\nÀ ce soir`);
    await a.until('importé', "return !document.querySelector('dialog')&&document.querySelector('.toasts').innerText.includes('importé')");
    const all = await a.inv('profiles');
    const added = all.find((p) => !before.includes(p.id));
    const from = all.find((p) => p.id === 'mon-r-glage');
    assert.deepEqual([added.left, added.right, added.lt, added.buttons], [from.left, from.right, from.lt, from.buttons]);
    await a.inv('delete_profile', { id: added.id });
    await a.ev('location.reload()').catch(() => {});
    await sleep(1500);
    await a.until('retour', "return !!document.querySelector('.prof select')", 20000);
  });
  await test('mesure du stick en simulation', async () => {
    await a.click('Diagnostic');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Diagnostic'");
    await a.click('Démarrer la mesure');
    await sleep(2400);
    await a.click('Terminer et analyser');
    await a.until('résultat', "return document.querySelector('.page').innerText.includes('Rayon maximal par secteur')");
    assert.match(await text('.page'), /En butée, il (va )?(le moins loin|aussi loin|atteint le maximum)/);
    await shot('diagnostic');
    // Choisir l'autre stick ne renomme pas un résultat déjà obtenu.
    await a.click('Droit');
    await a.until('autre stick', "return [...document.querySelectorAll('.page button')].some(b=>b.innerText==='Droit'&&(b.getAttribute('aria-pressed')==='true'||b.getAttribute('aria-checked')==='true'))");
    assert.match(await text('.page'), /Stick gauche : \d/);
    await a.click('Gauche');
  });
  await test('Ctrl+Alt+F11 : échange les profils A et B, jamais avec un réglage en cours', async () => {
    const was = (await a.inv('boot')).settings;
    const b = await a.inv('create_profile', { from: 'native', name: 'Essai B' });
    await a.inv('activate', { id: 'native' });
    await a.inv('save_settings', { settings: { ...was, compareProfile: b.id } });
    await a.ev('location.reload()').catch(() => {});
    await sleep(1500);
    await a.until('interface rechargée', "return !!document.querySelector('.prof select')", 20000);
    assert.equal((await a.inv('system_info')).swap, true, 'raccourci refusé par Windows');
    // Vraies touches, hors de la page : le raccourci doit marcher quand un jeu a le focus.
    const press = () => execFileSync('powershell', ['-NoProfile', '-Command', "$k=Add-Type -PassThru -Name K -MemberDefinition '[DllImport(\"user32.dll\")] public static extern void keybd_event(byte k,byte s,uint f,UIntPtr e);';foreach($f in 0,2){foreach($c in 0x11,0x12,0x7A){$k::keybd_event($c,0,$f,[UIntPtr]::Zero)}}"]);
    const now = async (active, other) => {
      await a.until(`${active} actif`, `return document.querySelector('.prof select').value==='${active}'`);
      const s = (await a.inv('boot')).settings;
      assert.deepEqual([s.activeProfile, s.compareProfile], [active, other]);
    };
    press();
    await now(b.id, 'native');
    press();
    await now('native', b.id);
    await a.until('un seul message', "return [...document.querySelectorAll('.toast')].filter(t=>t.innerText.includes('Profil actif')).map(t=>t.innerText.includes('Native')).join()==='true'");
    const p = structuredClone((await a.inv('boot')).profiles.find((x) => x.id === 'native'));
    p.left.curve.strength = 0.321;
    await a.inv('apply_draft', { profile: p, dirty: true });
    press();
    await a.until('refus', "return document.querySelector('.toasts').innerText.includes('profil inchangé')");
    await now('native', b.id);
    await a.inv('apply_draft', { profile: (await a.inv('boot')).profiles.find((x) => x.id === 'native'), dirty: false });
    await a.inv('activate', { id: was.activeProfile });
    await a.inv('save_settings', { settings: was });
    await a.inv('delete_profile', { id: b.id });
    await a.ev('location.reload()').catch(() => {});
    await sleep(1500);
    await a.until('retour', `return document.querySelector('.prof select')?.value==='${was.activeProfile}'`, 20000);
    await a.click('Simulation');
  });
  await test('mise à jour : proposée, refusée si elle est douteuse, annulable, puis vérifiée', async () => {
    const maj = join(a.dir, 'maj');
    const dialog = () => text('dialog');
    await a.click('Paramètres');
    await a.until('recherche au démarrage', "return !!document.querySelector('.page')?.innerText.includes('Vérifier maintenant')");
    assert.ok(github.asked.length >= 1, 'aucune recherche au démarrage');
    await a.click('Vérifier maintenant');
    await a.until('à jour', "return document.querySelector('.page').innerText.includes('VECTOR est à jour.')");
    assert.ok(!(await text('nav')).includes('Mettre à jour'));
    github.tag = 'v99.0.0';
    await a.click('Vérifier maintenant');
    await a.until('dialogue', "return document.querySelector('dialog')?.innerText.includes('VECTOR 99.0.0 est disponible')");
    assert.match(await dialog(), /Nouveautés\s+Ajouté\s+Essai de nouveautés <img src=x>/);
    assert.doesNotMatch(await dialog(), /Installer/);
    await shot('mise-a-jour');
    const go = () => a.ev("[...document.querySelectorAll('dialog button')].find(b=>b.innerText==='Mettre à jour').click()");
    github.bad = true;
    await go();
    await a.until('fichier douteux refusé', "return document.querySelector('dialog').innerText.includes('empreinte annoncée')", 15000);
    assert.ok(!existsSync(maj), 'un fichier douteux a été écrit');
    github.slow = true;
    github.bad = false;
    await go();
    await a.until('avancement', "return /Téléchargement en cours : [1-9]/.test(document.querySelector('dialog').innerText)", 15000);
    await a.ev("[...document.querySelectorAll('dialog button')].find(b=>b.innerText==='Annuler').click()");
    await a.until('annulée', "return document.querySelector('.toasts').innerText.includes('Mise à jour annulée')", 15000);
    assert.ok(!existsSync(maj));
    github.slow = false;
    // Version remplacée pendant que la fenêtre est ouverte : rien ne s'installe sans un nouvel accord.
    const open = "[...document.querySelectorAll('nav button')].find(b=>b.innerText==='Mettre à jour')";
    await a.until('fermé', "return !document.querySelector('dialog')");
    await a.ev(`${open}.click()`);
    await a.until('dialogue', "return !!document.querySelector('dialog')");
    github.tag = 'v99.0.1';
    await go();
    await a.until('remplacée', "return document.querySelector('dialog')?.innerText.includes('VECTOR 99.0.1 est disponible')&&document.querySelector('dialog').innerText.includes('a remplacé la 99.0.0')", 15000);
    assert.ok(!existsSync(maj));
    await closeDialog();
    await a.until('bouton du menu', "return [...document.querySelectorAll('nav button')].some(b=>b.innerText==='Mettre à jour')");
    await a.ev("[...document.querySelectorAll('nav button')].find(b=>b.innerText==='Mettre à jour').click()");
    await a.until('dialogue', "return !!document.querySelector('dialog')");
    await go();
    // En essai, rien n'est installé : le fichier vérifié reste là.
    await a.until('téléchargement fini', "return !document.querySelector('dialog progress')", 15000);
    assert.ok(readFileSync(join(maj, 'VECTOR-Setup-99.0.1.exe')).equals(github.file), await dialog());
    await closeDialog();
    // Des réglages en cours l'interdisent, même sans passer par l'interface. Sortie active : test Rust.
    const b = await a.inv('boot');
    const p = structuredClone(b.profiles.find((x) => x.id === b.settings.activeProfile));
    p.left.curve.strength = 0.123;
    await a.inv('apply_draft', { profile: p, dirty: true });
    await assert.rejects(a.inv('install_update'), /réglages en cours/);
    await a.inv('apply_draft', { profile: b.profiles.find((x) => x.id === p.id), dirty: false });
    github.tag = 'v0.0.1';
    // Première ouverture après une mise à jour : les nouveautés se proposent, une fois.
    const now = await a.inv('boot');
    assert.equal(now.settings.seenVersion, now.version, 'installation neuve prise pour une mise à jour');
    await a.inv('save_settings', { settings: { ...now.settings, seenVersion: '' } });
    await a.inv('check_update');
    await a.ev('location.reload()').catch(() => {});
    await sleep(1500);
    await a.until('nouveautés', "return [...document.querySelectorAll('nav button')].some(b=>b.innerText==='Nouveautés')", 20000);
    await a.ev("[...document.querySelectorAll('nav button')].find(b=>b.innerText==='Nouveautés').click()");
    await a.until('journal', `return document.querySelector('dialog details[open]')?.innerText.includes('votre version')`);
    await shot('nouveautes');
    await closeDialog();
    await a.until('vues', "return ![...document.querySelectorAll('nav button')].some(b=>b.innerText==='Nouveautés')");
    assert.equal((await a.inv('boot')).settings.seenVersion, now.version);
    // Recherche au démarrage coupée : plus aucune demande, et le bouton disparaît.
    const s = (await a.inv('boot')).settings;
    await a.inv('save_settings', { settings: { ...s, updates: false } });
    await a.inv('check_update');
    const asked = github.asked.length;
    await a.ev('location.reload()').catch(() => {});
    await sleep(3000);
    await a.until('interface rechargée', "return !!document.querySelector('nav')", 20000);
    await sleep(1500);
    assert.equal(github.asked.length, asked, 'recherche malgré le réglage');
    assert.ok(!(await text('nav')).includes('Mettre à jour'));
    await a.inv('save_settings', { settings: s });
    await a.click('Diagnostic');
  });
  await test('message de secours : caché au démarrage, puis visible si rien ne s’affiche', async () => {
    await a.ev("const p=document.createElement('p');p.id='attente';document.body.prepend(p)");
    const seen = () => a.ev("return getComputedStyle(document.getElementById('attente')).visibility");
    assert.equal(await seen(), 'hidden');
    await sleep(8500);
    assert.equal(await seen(), 'visible');
    await a.ev("document.getElementById('attente').remove()");
  });
  await test('diagnostic exporté : complet, sans rien de personnel', async () => {
    assert.equal(await a.ev("return document.getElementById('attente')"), null);
    await a.inv('export_diagnostic');
    const raw = readFileSync(join(a.dir, 'exports', 'diagnostic.json'), 'utf8');
    const d = JSON.parse(raw);
    assert.match(d.windows, /^\d+\.\d+\.\d+$/);
    assert.match(d.webview, /^\d+\./);
    assert.deepEqual([d.mode, d.halted, d.pad.connected, d.lastCut, d.lastCrash, d.crashThisRun], ['simulation', false, false, null, null, false]);
    assert.ok(Array.isArray(d.slots) && d.data.profiles > 1 && d.rateHz >= 250);
    const names = (await a.inv('boot')).profiles.map((p) => p.name);
    for (const s of [...names, a.dir, process.env.USERNAME]) assert.ok(!s || !raw.includes(JSON.stringify(s).slice(1, -1)), 'donnée personnelle dans le diagnostic');
    // Copié : même contenu, aux mesures près. Une vraie touche, le presse-papiers n'obéit qu'à un geste.
    await a.click('Diagnostic');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Diagnostic'");
    await a.ev("[...document.querySelectorAll('header button')].find(b=>b.innerText.trim()==='Copier').focus()");
    await a.key('Enter', 'Enter');
    await a.until('copié', "return document.querySelector('.toasts').innerText.includes('Diagnostic copié')");
    const clip = JSON.parse(execFileSync('powershell', ['-NoProfile', '-Command', 'Get-Clipboard -Raw'], { encoding: 'utf8' }));
    assert.deepEqual(Object.keys(clip), Object.keys(d));
    assert.equal(clip.version, d.version);
  });
  await test('calibration guidée jusqu’à la correction', async () => {
    await a.click('Calibration');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Calibration'");
    await a.click('Commencer');
    const signals = ['drift', 'rotation', 'rotation', 'rotation', 'rotation'];
    for (const [i, s] of signals.entries()) {
      await a.until(`étape ${i + 1}`, `return document.querySelectorAll('.steps .done').length===${i}`, 12000);
      await a.inv('set_signal', { signal: s, seed: 1 });
      await sleep(60);
      await a.click('Démarrer la capture');
    }
    // Dernière étape : poussé au début, puis lâché. Sans poussée, elle est refusée.
    await sleep(800);
    await a.inv('set_signal', { signal: 'drift', seed: 1 });
    await a.until('résultats', "return document.querySelector('.page').innerText.includes('Centre au repos')", 12000);
    // Une valeur à reporter dans un jeu ne sort jamais de données simulées.
    const said = await text('.page');
    assert.match(said, /Lâché, le stick s’arrête à/);
    assert.doesNotMatch(said, /dans le jeu|pour le jeu/);
    await shot('calibration');
    await a.click('Appliquer la correction');
    await a.until('brouillon modifié', "return !!document.querySelector('.dirty')");
    await a.key('z', 'KeyZ', CTRL);
    await a.until('annulé', "return !document.querySelector('.dirty')");
    // Profil changé entre l'analyse et l'application : seuls le centre et les zones mortes changent.
    await select('.prof select', 'native');
    const active = async (id) => {
      const end = Date.now() + 6000;
      while ((await a.inv('boot')).settings.activeProfile !== id) {
        assert.ok(Date.now() < end, `profil ${id} jamais activé`);
        await sleep(50);
      }
      await sleep(200); // le brouillon suit la réponse du moteur
    };
    await active('native');
    await a.click('Appliquer la correction');
    await a.until('correction', "return !!document.querySelector('.dirty')");
    await a.click('Stick Lab');
    await a.until('forme du nouveau profil', "return document.querySelector('aside select')?.value==='native'");
    await a.key('z', 'KeyZ', CTRL);
    await a.until('annulé', "return !document.querySelector('.dirty')");
    await select('.prof select', 'mon-r-glage');
    await active('mon-r-glage');
  });
  await test('suivi des calibrations : jamais une simulation, relu puis effacé', async () => {
    const f = join(a.dir, 'calibrations.json');
    assert.equal(existsSync(f), false, 'la calibration simulée a été gardée');
    assert.match(await a.ev("return window.__TAURI_INTERNALS__.invoke('keep_calibration',{side:'left',pad:'x'}).then(()=>'gardée',String)"), /simulation/);
    const open = async () => {
      await a.click('Stick Lab');
      await a.until('ailleurs', "return document.querySelector('h1')?.innerText!=='Calibration'");
      await a.click('Calibration');
      await a.until('page', "return document.querySelector('h1')?.innerText==='Calibration'");
    };
    // Sans manette branchée, le suivi montre le dernier modèle mesuré.
    const e = (at, x, side = 'left') => ({ at, side, pad: 'Manette d’essai', center: { x, y: 0 }, noise: 0.004, release: 0.006 });
    writeFileSync(f, JSON.stringify([e(1790000000000, 0.01), e(1795000000000, 0.9, 'right'), e(1798000000000, 0.04)]));
    await open();
    await a.until('suivi', "return document.querySelectorAll('.past tbody tr').length===2");
    assert.match(await text('.page'), /3,0 points plus loin du centre/);
    assert.match((await text('.game')).replaceAll('\u00a0', ' '), /7 %, soit 0,07.*D’après votre calibration du \d/s);
    await shot('calibration-suivi');
    // Le centre mesuré se reporte sur les autres profils, sans toucher au reste.
    const kept = (await a.inv('boot')).settings;
    const list = await a.inv('profiles');
    const other = list.find((p) => p.id !== 'native' && p.id !== kept.activeProfile);
    await a.inv('save_settings', { settings: { ...kept, compareProfile: null } });
    const openShare = async () => {
      await a.until('suivi relu', "return [...document.querySelectorAll('.page button')].some(b=>b.textContent.includes('Corriger aussi'))");
      await a.click('Corriger aussi d’autres profils…');
      await a.until('dialogue', "return !!document.querySelector('dialog')");
    };
    await openShare();
    assert.equal(await a.ev(`return !!document.querySelector('dialog input[value="native"]')||!!document.querySelector('dialog input[value="${kept.activeProfile}"]')`), false);
    await a.ev(`[...document.querySelectorAll('dialog input:checked')].forEach(e=>e.click());document.querySelector('dialog input[value="${other.id}"]').click()`);
    await shot('calibration-centre');
    await a.ev("document.querySelector('dialog .btn.primary').click()");
    await a.until('corrigé', "return !document.querySelector('dialog')&&document.querySelector('.toasts').innerText.includes('Centre du stick gauche enregistré')");
    for (const now of await a.inv('profiles')) {
      const was = list.find((p) => p.id === now.id);
      const want = now.id === other.id ? { ...was, updatedAt: now.updatedAt, left: { ...was.left, center: { x: 0.04, y: 0 } } } : was;
      assert.deepEqual(now, want);
    }
    // Remis par le même chemin : l'interface et le disque restent d'accord.
    writeFileSync(f, JSON.stringify([e(1799000000000, other.left.center.x)]));
    await open();
    await openShare();
    await a.ev(`[...document.querySelectorAll('dialog input:checked')].forEach(e=>e.click());document.querySelector('dialog input[value="${other.id}"]').click()`);
    await a.ev("document.querySelector('dialog .btn.primary').click()");
    await a.until('remis', "return !document.querySelector('dialog')");
    assert.deepEqual((await a.inv('profiles')).find((p) => p.id === other.id).left.center, other.left.center);
    await a.inv('save_settings', { settings: kept });
    // Illisible : annoncé, et laissé tel quel.
    writeFileSync(f, '{');
    await open();
    await a.until('illisible', "return document.querySelector('.page').innerText.includes('Suivi des calibrations illisible')");
    assert.equal(readFileSync(f, 'utf8'), '{');
    await a.click('Effacer le suivi');
    await a.until('focus sur le choix prudent', "return document.activeElement?.innerText==='Garder'");
    await a.click('Effacer');
    await a.until('effacé', "return !document.querySelector('.page').innerText.includes('Effacer')");
    assert.equal(existsSync(f), false);
  });
  await test('dialogue de sortie : prérequis affichés, activation bloquée', async () => {
    await a.click('Sortie inactive');
    await a.until('dialogue', "return document.querySelector('dialog')?.innerText.includes('Quittez la simulation')");
    assert.equal(await a.ev("return document.querySelector('dialog .btn.primary').disabled"), true);
    await shot('sortie');
    // La case des vibrations est enregistrée, et garde son état à la réouverture.
    const box = "[...document.querySelectorAll('dialog label')].find(l=>l.innerText.includes('vibrer')).querySelector('input')";
    for (const want of [false, true]) {
      assert.equal(await a.ev(`return ${box}.checked`), !want);
      await a.ev(`${box}.click()`);
      await sleep(300);
      await closeDialog();
      await a.click('Sortie inactive');
      await a.until('dialogue rouvert', "return !!document.querySelector('dialog')");
      assert.equal(await a.ev(`return ${box}.checked`), want);
      assert.equal((await a.inv('boot')).settings.rumble, want);
    }
    await closeDialog();
  });
  await test('sortie active, jouée à la place du moteur : contrôle de la manette virtuelle', async () => {
    await a.ev("const real=window.fetch;window.realFetch=real;window.echo=true;window.fetch=async(u,...r)=>{const got=await real.call(window,u,...r);if(!String(u).endsWith('/frame')||!got.ok)return got;const f=await got.json();f.mode='output';f.virtualSlot=1;f.trace.output={left:{x:0.8,y:0},right:{x:0,y:0},lt:0,rt:0,buttons:0};f.observed=window.echo?f.trace.output:null;return new Response(JSON.stringify(f),{status:got.status,headers:got.headers})}");
    try {
      await a.click('Diagnostic');
      await a.until('sortie affichée', "return [...document.querySelectorAll('.page button')].some(b=>b.innerText.includes('Gérer la sortie'))");
      await a.click('Gérer la sortie');
      await a.until('contrôle réussi', "return document.querySelector('dialog [role=status]')?.innerText.includes('Contrôle réussi')");
      await shot('sortie-controle');
      await a.until('contrôle noté', "return JSON.parse(await window.__TAURI_INTERNALS__.invoke('diagnostic_text')).lastEcho?.state==='ok'");
      await a.ev('window.echo=false');
      await a.until('absence signalée', "return document.querySelector('dialog [role=status]')?.innerText.includes('ne montre pas la manette')");
    } finally {
      await a.ev('window.fetch=window.realFetch;delete window.realFetch;delete window.echo');
    }
    await closeDialog();
  });
  await test('liens : pilote officiel proposé, cible inconnue refusée', async () => {
    await a.click('Sortie inactive');
    await a.until('dialogue', "return !!document.querySelector('dialog')");
    const links = await a.ev("return [...document.querySelectorAll('dialog .link')].map(b=>b.innerText)");
    assert.ok(links.includes('Guide de la sortie'));
    if ((await a.inv('system_info')).vigem === 'absent') assert.ok(links.some((l) => l.includes('ViGEmBus 1.22.0')));
    await closeDialog();
    await assert.rejects(a.inv('open', { target: 'https://exemple.invalid' }));
  });
  await test('petit écran, zoom 150 et 200 %', async () => {
    await a.click('Stick Lab');
    for (const [w, h, s] of [[780, 560, 1], [1024, 640, 1.5], [512, 344, 2]]) {
      await a.size(w, h, s);
      await sleep(400);
      assert.equal(await a.ev("const l=document.querySelector('.lab');return document.documentElement.scrollWidth<=innerWidth&&l.scrollWidth<=l.clientWidth"), true, `débordement à ${w}`);
      await shot(`lab-${w}`);
    }
    const g = await a.ev("const l=document.querySelector('.lab');return [document.querySelector('.lab .plot').clientHeight,l.scrollHeight-l.clientHeight]");
    assert.ok(g[0] >= 340 && g[1] > 0, `graphique de ${g[0]} px, défilement de ${g[1]} px`);
    // Toutes les pages : rien ne sort à droite, et le bas reste atteignable. Tous les défauts d'un coup.
    const bad = [];
    const over = `const w=innerWidth,out=[...document.querySelectorAll('.page *, dialog *')].filter(e=>{const r=e.getBoundingClientRect();if(!r.width||r.right<=w+1)return false;for(let p=e.parentElement;p;p=p.parentElement)if(p!==document.querySelector('.page')&&/auto|scroll|hidden/.test(getComputedStyle(p).overflowX))return false;return true}).slice(0,3).map(e=>e.tagName+'.'+e.className+' '+(e.innerText||'').slice(0,30));const p=document.querySelector('.page');return [document.documentElement.scrollWidth>w?'page élargie':'',p&&p.scrollWidth>p.clientWidth+1?'contenu élargi':'',...out].filter(Boolean).join(' | ')`;
    for (const [w, h, s] of [[760, 440, 1], [512, 344, 2]]) {
      await a.size(w, h, s);
      for (const n of ['Accueil', 'Courbes', 'Gâchettes', 'Boutons', 'Calibration', 'Diagnostic', 'Profils', 'Paramètres']) {
        await a.click(n);
        await a.until(n, `return document.title.startsWith('${n}')`);
        await sleep(250);
        const o = await a.ev(over);
        if (o) bad.push(`${n} à ${w} : ${o}`);
        await shot(`petit-${w}-${n}`);
      }
      await a.click('Profils');
      await a.until('page', "return !!document.querySelector('.list .acts button')");
      for (const open of ["[...document.querySelectorAll('.list li.on .acts button')].find(b=>b.innerText.trim()==='Partager').click()", "[...document.querySelectorAll('header button')].find(b=>b.innerText==='Importer un profil').click()"]) {
        await a.ev(open);
        await a.until('dialogue', "return !!document.querySelector('dialog .code')");
        await sleep(250);
        const o = await a.ev(over);
        if (o) bad.push(`dialogue à ${w} : ${o}`);
        // Le dernier bouton se montre en défilant, sans sortir de la fenêtre.
        const seen = await a.ev("const b=[...document.querySelectorAll('dialog .btn')].at(-1);b.scrollIntoView({block:'nearest'});const r=b.getBoundingClientRect();return r.top>=0&&r.bottom<=innerHeight");
        if (!seen) bad.push(`dialogue à ${w} : bouton hors de portée`);
        await shot(`petit-${w}-dialogue-${open.includes('Partager') ? 'partager' : 'importer'}`);
        await closeDialog();
      }
    }
    await a.size(1360, 860); // avant le verdict : un échec ici ne doit pas gêner les essais suivants
    assert.deepEqual(bad, []);
  });
  await test('dialogues : bouton Fermer, refus visible, focus rendu', async () => {
    await a.click('Profils');
    await a.until('liste', "return !!document.querySelector('.list')");
    await a.ev("[...document.querySelectorAll('.acts button')].find(b=>b.textContent.trim()==='Dupliquer').focus()");
    for (const label of ['Fermer', 'Annuler']) {
      await a.ev('document.activeElement.click()');
      await a.until('dialogue', "return !!document.querySelector('dialog')");
      assert.equal(await a.ev('return document.activeElement.tagName'), 'INPUT');
      await a.ev(`[...document.querySelectorAll('dialog button')].find(b=>(b.getAttribute('aria-label')??b.textContent.trim())==='${label}').click()`);
      await a.until('focus rendu', "return !document.querySelector('dialog')&&document.activeElement.textContent.trim()==='Dupliquer'");
    }
    // Un refus pendant qu'un dialogue est ouvert : lisible dedans.
    await a.click('Stick Lab');
    await sleep(300);
    if (!(await a.ev("return !!document.querySelector('aside select')"))) await a.click('Panneau de réglages');
    await a.until('réglages', "return !!document.querySelector('aside select')");
    await type('Extérieure, valeur exacte', '5');
    await a.until('modification', "return !!document.querySelector('.dirty')");
    await a.click('Profils');
    await a.until('liste', "return !!document.querySelector('.list li.on')");
    await a.ev("[...document.querySelectorAll('.list li.on button')].find(b=>b.textContent.trim()==='Historique').click()");
    await a.until('versions', "return !!document.querySelector('dialog .revs button')");
    await a.ev("[...document.querySelectorAll('dialog .revs button')].find(b=>b.textContent.trim()==='Restaurer').click()");
    await a.until('refus', "return !!document.querySelector('dialog .note.warn')");
    await closeDialog();
    await a.click('Abandonner les modifications');
    await a.until('abandon', "return !document.querySelector('.dirty')");
  });
  await test('contraste élevé de Windows : choix en cours visibles', async () => {
    await a.cmd('Emulation.setEmulatedMedia', { features: [{ name: 'forced-colors', value: 'active' }] });
    await a.click('Stick Lab');
    await sleep(400);
    const bg = await a.ev("return ['.seg [aria-checked=true]','.seg [aria-checked=false]'].map(s=>getComputedStyle(document.querySelector(s)).backgroundColor)");
    assert.notEqual(bg[0], bg[1]);
    await shot('contraste-lab');
    await a.click('Paramètres');
    await sleep(400);
    await shot('contraste-parametres');
    await a.cmd('Emulation.setEmulatedMedia', { features: [] });
  });
  await test('Ctrl+S : valeur tapée comprise, réglage modifié pendant l’écriture conservé', async () => {
    await a.click('Stick Lab');
    if (!(await a.ev("return !!document.querySelector('aside select')"))) await a.click('Panneau de réglages');
    await a.until('réglages', "return !!document.querySelector('aside select')");
    const saved = async () => (await a.inv('profiles')).find((p) => p.id === 'mon-r-glage').left;
    await a.ev("const e=document.querySelector('[aria-label=\"Intérieure, valeur exacte\"]');e.focus();e.select()");
    await a.cmd('Input.insertText', { text: '7,5' });
    await a.key('s', 'KeyS', CTRL); // sans Entrée ni Tab
    await a.until('enregistré', "return !document.querySelector('.dirty')");
    assert.equal((await saved()).deadzone.innerX, 0.075);
    // Un second réglage part dans le même instant que l'enregistrement.
    await select('aside select', 'circle');
    await a.until('modifié', "return !!document.querySelector('.dirty')");
    await a.ev("dispatchEvent(new KeyboardEvent('keydown',{key:'s',code:'KeyS',ctrlKey:true}));const e=document.querySelector('aside select');e.value='diamond';e.dispatchEvent(new Event('change',{bubbles:true}))");
    await sleep(600);
    assert.equal((await saved()).output.kind, 'circle');
    assert.equal(await a.ev("return document.querySelector('aside select').value"), 'diamond');
    assert.equal(await a.ev("return !!document.querySelector('.dirty')"), true);
    await a.key('s', 'KeyS', CTRL);
    await a.until('tout est enregistré', "return !document.querySelector('.dirty')");
    assert.equal((await saved()).output.kind, 'diamond');
    // Un refus corrigé au clavier, puis Ctrl+S sans Entrée : enregistré du premier coup.
    await type('Extérieure, valeur exacte', '50');
    await type('Intérieure, valeur exacte', '50');
    await a.until('refus', "return !!document.querySelector('.top .note.error')");
    await a.ev("const e=document.querySelector('[aria-label=\"Intérieure, valeur exacte\"]');e.focus();e.select()");
    await a.cmd('Input.insertText', { text: '7,5' });
    await a.key('s', 'KeyS', CTRL);
    await a.until('enregistré du premier coup', "return !document.querySelector('.dirty')&&!document.querySelector('.top .note.error')");
    assert.equal((await saved()).deadzone.outerX, 0.5);
    await type('Extérieure, valeur exacte', '0');
    await a.key('s', 'KeyS', CTRL);
    await a.until('remis', "return !document.querySelector('.dirty')");
  });
  await test('profil actif modifié : ni suppression muette, ni copie sans les réglages en cours', async () => {
    const id = (await a.inv('boot')).settings.activeProfile;
    const one = async (x) => (await a.inv('profiles')).find((p) => p.id === x);
    const before = await one(id);
    await a.click('Stick Lab');
    await a.until('champ', "return !!document.querySelector('[aria-label=\"Extérieure, valeur exacte\"]')");
    await type('Extérieure, valeur exacte', '12');
    await a.until('modifié', "return !!document.querySelector('.dirty')");
    await a.click('Profils');
    await a.until('profils', "return document.querySelector('h1')?.innerText==='Profils'");
    await a.click(`Supprimer ${before.name}`);
    await a.until('refus', "return document.querySelector('.toasts').innerText.includes('Enregistrez ou annulez')&&!document.querySelector('dialog')");
    await a.ev("[...document.querySelectorAll('.list li.on button')].find(b=>b.textContent.trim()==='Dupliquer').click()");
    await a.until('annoncé', "return document.querySelector('dialog')?.innerText.includes('Vos réglages en cours vont dans la copie')");
    await shot('profils-copie');
    await a.ev("document.querySelector('dialog form').requestSubmit()");
    await a.until('copie active', "return !document.querySelector('dialog')&&!document.querySelector('.dirty')&&document.querySelector('.list li.on b').innerText.endsWith('(copie)')");
    const copy = await one((await a.inv('boot')).settings.activeProfile);
    assert.equal(copy.left.deadzone.outerX, 0.12);
    assert.deepEqual(await one(id), before, 'l’original garde sa version enregistrée');
    await a.click(`Supprimer ${copy.name}`);
    await a.until('Native annoncé', "return document.querySelector('dialog')?.innerText.includes('prendra sa place')");
    await a.ev("document.querySelector('dialog form').requestSubmit()");
    await a.until('Native actif', "return !document.querySelector('dialog')&&document.querySelector('.prof select').value==='native'");
    await select('.prof select', id);
    await a.until('retour', `return document.querySelector('.prof').dataset.actif===${JSON.stringify(id)}`);
  });
  await test('changer de profil avec des réglages en cours : rester, enregistrer ou abandonner', async () => {
    const id = (await a.inv('boot')).settings.activeProfile;
    const outer = async (x) => (await a.inv('profiles')).find((p) => p.id === x).left.deadzone.outerX;
    const before = await outer(id);
    const at = (x) => a.until(x + ' actif', `return !document.querySelector('dialog')&&!document.querySelector('.dirty')&&document.querySelector('.prof').dataset.actif===${JSON.stringify(x)}`);
    const change = async (v) => {
      await a.click('Stick Lab');
      await a.until('champ', "return !!document.querySelector('[aria-label=\"Extérieure, valeur exacte\"]')");
      await type('Extérieure, valeur exacte', v);
      await a.until('modifié', "return !!document.querySelector('.dirty')");
    };
    const press = (t) => a.ev(`[...document.querySelectorAll('dialog button')].find(b=>b.textContent.trim()===${JSON.stringify(t)}).click()`);
    const asked = () => a.until('question', "return document.querySelector('dialog')?.innerText.includes('ne sont pas enregistrés')");
    const bar = () => a.ev("return document.querySelector('.top').offsetHeight");
    await a.size(1360, 860);
    const calm = await bar();
    await change('14');
    assert.equal(await bar(), calm, 'la barre du haut passe à la ligne au premier réglage');
    // Annuler et Rétablir, visibles hors de la page Courbes.
    await a.click('Annuler le dernier réglage');
    await a.until('annulé', "return !document.querySelector('.dirty')");
    await a.click('Rétablir le réglage');
    await a.until('rétabli', "return !!document.querySelector('.dirty')");
    await select('.prof select', 'native');
    await asked();
    assert.equal(await a.ev('return document.activeElement.textContent.trim()'), 'Rester ici');
    await shot('profil-question');
    await press('Rester ici');
    await a.until('fermé', "return !document.querySelector('dialog')&&!!document.querySelector('.dirty')");
    assert.equal(await a.ev("return document.querySelector('.prof select').value"), id);
    // Depuis la page Profils, même question.
    await a.click('Profils');
    await a.until('profils', "return document.querySelector('h1')?.innerText==='Profils'");
    await a.click('Activer Native');
    await asked();
    await press('Abandonner et passer');
    await at('native');
    assert.equal(await outer(id), before);
    await select('.prof select', id);
    await at(id);
    await change('14');
    await select('.prof select', 'native');
    await asked();
    await press('Enregistrer et passer');
    await at('native');
    assert.equal(await outer(id), 0.14);
    // Native est verrouillé : ses réglages vont dans un nouveau profil, puis le passage se fait.
    await change('9');
    assert.equal(await bar(), calm, 'la barre du haut passe à la ligne depuis Native');
    await select('.prof select', id);
    await asked();
    await press('Enregistrer sous…');
    await a.until('nom', "return !!document.querySelector('dialog input')");
    await a.ev("const e=document.querySelector('dialog input');e.value='Passage';e.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('dialog form').requestSubmit()");
    await at(id);
    const made = (await a.inv('profiles')).find((p) => p.name === 'Passage');
    assert.equal(made.left.deadzone.outerX, 0.09);
    // Remis comme avant pour les essais suivants.
    await a.click('Profils');
    await a.until('créé', "return !!document.querySelector('[aria-label=\"Supprimer Passage\"]')");
    await a.click('Supprimer Passage');
    await a.until('suppression', "return !!document.querySelector('dialog form')");
    await a.ev("document.querySelector('dialog form').requestSubmit()");
    await a.until('supprimé', "return !document.querySelector('dialog')&&!document.querySelector('[aria-label=\"Supprimer Passage\"]')");
    await change(String(before * 100).replace('.', ','));
    await a.key('s', 'KeyS', CTRL);
    await a.until('enregistré', "return !document.querySelector('.dirty')");
  });
  await test('profil lent à s’activer : un réglage touché entre-temps n’est pas perdu', async () => {
    const id = (await a.inv('boot')).settings.activeProfile;
    await a.click('Stick Lab');
    await a.until('champ', "return !!document.querySelector('[aria-label=\"Extérieure, valeur exacte\"]')");
    // Seule la première activation traîne.
    await a.ev("const real=window.fetch;window.realFetch=real;window.lent=true;window.fetch=async(u,...r)=>{const slow=window.lent&&String(u).endsWith('/activate');if(slow)window.lent=false;const got=await real.call(window,u,...r);if(slow)await new Promise(f=>setTimeout(f,1500));return got}");
    try {
      await select('.prof select', 'native');
      await type('Extérieure, valeur exacte', '17');
      await a.until('modifié', "return !!document.querySelector('.dirty')");
      await a.until('annoncé', "return document.querySelector('.toasts').innerText.includes('Le changement de profil n’a pas été gardé')");
    } finally {
      await a.ev('window.fetch=window.realFetch;delete window.realFetch;delete window.lent');
    }
    assert.equal((await a.inv('boot')).settings.activeProfile, id);
    assert.ok(await a.ev("return !!document.querySelector('.dirty')"), 'réglage perdu');
    assert.equal(await a.ev("return document.querySelector('[aria-label=\"Extérieure, valeur exacte\"]').value"), '17,0');
    await a.until('liste', `return document.querySelector('.prof select').value===${JSON.stringify(id)}`);
    await a.click('Abandonner les modifications');
    await a.until('abandonné', "return !document.querySelector('.dirty')");
  });
  await test('erreur visible dans un dialogue ouvert', async () => {
    await a.click('Profils');
    await a.until('profils', "return document.querySelector('h1')?.innerText==='Profils'");
    await a.ev("[...document.querySelectorAll('.list button')].filter(b=>b.textContent.trim()==='Dupliquer').at(-1).click()");
    await a.until('dialogue', "return !!document.querySelector('dialog input')");
    await a.ev("const e=document.querySelector('dialog input');e.value='   ';e.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('dialog form').requestSubmit()");
    await a.until('erreur', "return !!document.querySelector('dialog [role=alert]')?.innerText.includes('entre 1 et 60')");
    await shot('dialogue-erreur');
    await closeDialog();
  });
  await test('graphique au clavier : position lue, puis effacée', async () => {
    await a.click('Stick Lab');
    await a.until('graphique', "return !!document.querySelector('canvas[tabindex]')");
    await a.ev("document.querySelector('canvas[tabindex]').focus()");
    const spoken = "document.querySelector('.spoken').textContent";
    await a.key('ArrowRight', 'ArrowRight');
    await a.until('centre', `return ${spoken}.startsWith('Stick')`);
    for (let i = 0; i < 25; i++) await a.key('ArrowRight', 'ArrowRight');
    await a.until('butée', `return /^Stick \\+1,000?/.test(${spoken})`);
    await shot('sonde-clavier');
    await a.key('Escape', 'Escape');
    await a.until('effacé', `return ${spoken}===''`);
  });
  await test('clavier seul : rien ne change ni ne se perd par surprise', async () => {
    // Une touche simulée ne recharge pas forcément la page : c'est le refus lui-même qui est vérifié.
    for (const key of ['F3', 'F5', 'F7']) assert.equal(await a.ev(`return dispatchEvent(new KeyboardEvent('keydown',{key:'${key}',cancelable:true}))`), false, key);
    // Une flèche sur la liste fermée l'ouvre, sans activer le profil voisin.
    await a.ev("document.querySelector('.prof select').focus()");
    assert.ok(await a.ev("return document.querySelector('.prof select').selectedIndex") > 0);
    await a.key('ArrowUp', 'ArrowUp');
    await a.until('liste ouverte', "return document.querySelector('.prof select').matches(':open')");
    await sleep(200);
    await a.ev('document.activeElement.blur()');
    assert.equal((await a.inv('boot')).settings.activeProfile, 'mon-r-glage');
    const inner = '[aria-label="Intérieure, valeur exacte"]';
    await a.ev(`const e=document.querySelector('${inner}');e.focus();e.select()`);
    // Échap rend la valeur, et n'agit que sur la frappe.
    await a.cmd('Input.insertText', { text: '33' });
    const toasts = await a.ev("return document.querySelectorAll('.toast').length");
    await a.key('Escape', 'Escape');
    await a.until('frappe annulée', `return document.querySelector('${inner}').value==='7,5'`);
    assert.equal(await a.ev("return document.querySelectorAll('.toast').length"), toasts);
    await a.ev(`document.querySelector('${inner}').select()`);
    await a.cmd('Input.insertText', { text: '20' });
    await a.key('ArrowUp', 'ArrowUp');
    await a.until('ajustée depuis la valeur tapée', `return document.querySelector('${inner}').value==='20,1'`);
    await a.key('z', 'KeyZ', CTRL);
    await a.until('annulé sans quitter le champ', `return document.querySelector('${inner}').value==='7,5'&&!document.querySelector('.dirty')`);
    // Fenêtre étroite : Échap referme le panneau et rend le focus à son bouton.
    await a.size(780, 560);
    await sleep(300);
    if (!(await a.ev("return !!document.querySelector('aside select')"))) await a.click('Panneau de réglages');
    await a.until('panneau', "return !!document.querySelector('aside select')");
    await a.ev("document.querySelector('aside select').focus()");
    await a.key('Escape', 'Escape');
    await a.until('panneau fermé', "return !document.querySelector('aside')&&document.activeElement.getAttribute('aria-label')==='Panneau de réglages'");
    await a.size(1360, 860);
    await a.key('7', 'Digit7', CTRL);
    await a.until('contenu prêt à défiler', "return document.querySelector('h1')?.innerText==='Diagnostic'&&document.activeElement.classList.contains('page')");
  });
  await test('débutant : indisponibilités expliquées, sortie de la simulation proposée', async () => {
    const acts = ".list li:first-child .acts button";
    await a.click('Profils');
    await a.until('liste', `return !!document.querySelector('${acts}')`);
    await a.ev(`document.querySelector('${acts}[aria-label^=Supprimer]').click()`);
    await a.until('raison', "return document.querySelector('.toasts').innerText.includes('ne peut pas être supprimé')");
    await a.key('Escape', 'Escape');
    await a.until('message fermé', "return !document.querySelector('.toasts').innerText.includes('ne peut pas être supprimé')");
    assert.equal(await a.ev("return !!document.querySelector('dialog')"), false);
    await a.inv('set_signal', { signal: 'rotation', seed: 1 });
    await a.click('Calibration');
    await a.until('avertissement', "return document.querySelector('.page').innerText.includes('seule une vraie manette')");
    await a.click('Commencer');
    await a.until('repos', "return document.querySelector('.page').innerText.includes('Démarrer la capture')");
    await a.click('Démarrer la capture');
    // Le stick tourne pendant l'étape repos : refusée tout de suite, sans passer à la rotation.
    await a.until('échec immédiat', "return document.querySelector('.note.error')?.innerText.includes('repos')", 12000);
    assert.equal(await a.ev("return document.querySelectorAll('.steps .done').length"), 0);
    await a.click('Abandonner');
    await a.click('Accueil');
    await a.click('Quitter la simulation');
    await a.until('analyse', "return document.querySelector('.dev').innerText.includes('Aucune manette')");
    await shot('accueil-sans-manette');
    await a.click('Boutons');
    await a.until('explication', "return !!document.querySelector('.note.analysis')");
    await shot('boutons-analyse');
    await a.click('Simulation');
    await a.until('simulation', "return document.querySelector('.dev').innerText.includes('Simulation')");
  });
  await test('animations réduites et accent', async () => {
    const s = (await a.inv('boot')).settings;
    await a.click('Paramètres');
    await a.until('page', "return document.querySelector('h1')?.innerText==='Paramètres'");
    await a.click('Réduites');
    await a.until('réduites', "return document.documentElement.dataset.motion==='reduced'");
    // Deux paramètres changés dans le même instant : aucun ne doit effacer l'autre.
    await a.ev("const b=(l)=>[...document.querySelectorAll('.page button')].find(x=>(x.getAttribute('aria-label')??x.textContent.trim())===l);b('Complètes').click();b('Orange').click();b('Réduites').click()");
    await a.until('accent', "return document.documentElement.style.getPropertyValue('--accent')==='#FFA86B'&&document.documentElement.dataset.motion==='reduced'");
    await sleep(300);
    const kept = (await a.inv('boot')).settings;
    assert.deepEqual([kept.accent, kept.motion], ['#FFA86B', 'reduced']);
    await shot('parametres');
    await assert.rejects(a.inv('save_settings', { settings: { ...s, accent: 'red' } }), /accent/);
  });
  await test('thèmes : chaque page et chaque graphique les suivent', async () => {
    const themes = JSON.parse(readFileSync(new URL('../src/lib/themes.json', import.meta.url), 'utf8'));
    const rgb = (h) => `rgb(${[1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)).join(', ')})`;
    const pick = async (id) => {
      await a.click('Paramètres');
      await a.until('choix', `return !!document.querySelector('input[name=theme][value=${id}]')`);
      await a.ev(`document.querySelector('input[name=theme][value=${id}]').click()`);
    };
    for (const t of [...themes.slice(1), themes[0]]) {
      await pick(t.id);
      await a.until(t.name, `return document.documentElement.dataset.theme==='${t.id}'&&getComputedStyle(document.body).backgroundColor==='${rgb(t.bg)}'`);
      assert.equal((await a.inv('boot')).settings.theme, t.id);
      await shot(`theme-${t.id}-parametres`);
      await a.click('Stick Lab');
      await a.until('graphique', "return !!document.querySelector('.stage canvas')");
      await sleep(400);
      // La grille dessinée prend la couleur du thème : la page seule ne le prouverait pas.
      const drawn = await a.ev(`const c=document.querySelector('.stage canvas');const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=0;i<d.length;i+=4)if(d[i+3]===255&&Math.abs(d[i]-${parseInt(t.grid.slice(1, 3), 16)})<3&&Math.abs(d[i+1]-${parseInt(t.grid.slice(3, 5), 16)})<3&&Math.abs(d[i+2]-${parseInt(t.grid.slice(5, 7), 16)})<3)n++;return n`);
      assert.ok(drawn > 200, `${t.name} : grille absente (${drawn} points)`);
      await shot(`theme-${t.id}-lab`);
      for (const [page, n] of [['Accueil', 'accueil'], ['Courbes', 'courbes'], ['Gâchettes', 'gachettes']]) if (shots) { await a.click(page); await shot(`theme-${t.id}-${n}`); }
    }
    // Petite fenêtre : choisir un thème au clavier ne doit pas pousser la barre du haut hors de l'écran.
    await a.size(760, 440);
    await a.click('Paramètres');
    await a.ev("const i=document.querySelector('input[name=theme][value=sand]');i.focus();i.click()");
    await a.until('petite fenêtre', "return document.documentElement.dataset.theme==='sand'");
    await sleep(300);
    assert.equal(await a.ev("return document.documentElement.scrollTop+document.body.scrollTop+document.querySelector('.shell').scrollTop"), 0, 'interface décalée');
    assert.ok(await a.ev("return document.querySelector('.top').getBoundingClientRect().top===0"));
    await shot('theme-petite-fenetre');
    await a.size(1360, 860);
    await pick('system');
    await a.until('selon Windows', "return document.documentElement.dataset.theme===(matchMedia('(prefers-color-scheme: light)').matches?'light':'vector')");
    await pick('vector');
    await a.until('retour', "return document.documentElement.dataset.theme==='vector'");
    const s = (await a.inv('boot')).settings;
    await assert.rejects(a.inv('save_settings', { settings: { ...s, theme: 'rose' } }), /Thème/);
    // Un accent trop sombre, choisi à la main, est éclairci à l'écran et gardé tel quel.
    await a.ev("const i=document.querySelector('input[type=color]');i.value='#101080';i.dispatchEvent(new Event('change',{bubbles:true}))");
    await a.until('accent libre', "return !!document.querySelector('.own.on')&&!/101080|ffa86b/i.test(document.documentElement.style.getPropertyValue('--accent'))");
    assert.equal((await a.inv('boot')).settings.accent, '#101080');
    await a.click('Orange');
    await a.until('accent rendu', "return document.documentElement.style.getPropertyValue('--accent')==='#FFA86B'");
  });
  await test('manette 3D : inactive au départ, puis dessinée et animée', async () => {
    await a.click('Accueil');
    await a.until('dessin 2D', "return !!document.querySelector('.pad svg')&&!document.querySelector('.pad canvas')");
    assert.equal(a.requests.some((u) => u.includes('manette')), false, 'modèle chargé sans avoir été demandé');
    await a.click('3D');
    await a.until('modèle', "return !!document.querySelector('canvas.ready')", 15000);
    const clip = await a.ev("const r=document.querySelector('canvas.ready').getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height,scale:1}");
    const pic = async () => (await a.cmd('Page.captureScreenshot', { format: 'png', clip })).data;
    await sleep(700);
    const p = await pic();
    assert.ok(p.length > 60000, `image presque vide : ${p.length}`);
    await sleep(300);
    assert.notEqual(await pic(), p, 'la manette ne bouge pas');
    for (const v of ['Face', 'Tranche', 'Dos']) { await a.click(v); await shot(`3d-${v.toLowerCase()}`); }
    const loads = () => a.requests.filter((u) => u.includes('manette') && u.includes('.glb')).length;
    assert.equal(loads(), 1);
    await a.click('Stick Lab');
    await a.click('Manette 3D');
    await a.until('3D du Stick Lab', "return !!document.querySelector('canvas.ready')", 15000);
    await shot('3d-lab');
    // Le modèle est gardé d'une page à l'autre, et se dessine toujours.
    await a.click('Accueil');
    await a.until('retour', "return !!document.querySelector('.pad canvas.ready')");
    await sleep(300);
    const back = await pic();
    await sleep(300);
    assert.ok(back.length > 60000 && (await pic()) !== back, 'manette figée ou vide au retour');
    assert.equal(loads(), 1, 'modèle rechargé');
    // Désactivée, la 3D rend sa mémoire tout de suite : la réactiver recharge le modèle.
    await a.click('2D');
    await a.until('dessin 2D', "return !document.querySelector('.pad canvas')");
    await sleep(300);
    await a.click('3D');
    await a.until('modèle rechargé', "return !!document.querySelector('.pad canvas.ready')", 15000);
    assert.equal(loads(), 2, 'modèle gardé malgré la désactivation');
    // Carte graphique qui redémarre, comme après une veille : dessin 2D, mais la 3D reste choisie et revient.
    await a.ev("document.querySelector('.pad canvas').getContext('webgl2').getExtension('WEBGL_lose_context').loseContext()");
    await a.until('dessin 2D', "return !document.querySelector('.pad canvas')&&document.querySelector('.toasts').innerText.includes('carte graphique')");
    assert.equal((await a.inv('boot')).settings.pad3d, true, 'choix de la 3D perdu');
    // Juste après, le navigateur peut encore refuser la 3D : le choix reste le même.
    const before = a.logs.length;
    await a.ev("const P=HTMLCanvasElement.prototype;window.__get=P.getContext;window.__refus=0;P.getContext=function(k,...r){if(String(k).startsWith('webgl')){window.__refus++;return null}return window.__get.call(this,k,...r)}");
    await a.click('3D');
    await a.until('3D refusée', "return window.__refus>0&&!document.querySelector('.pad canvas')", 15000);
    await sleep(300);
    assert.equal((await a.inv('boot')).settings.pad3d, true, 'choix de la 3D perdu après un refus');
    await a.ev('HTMLCanvasElement.prototype.getContext=window.__get');
    // Le refus provoqué est signalé par three.js, et lui seul : toute autre erreur reste comptée à la fin.
    const said = a.logs.splice(before);
    a.logs.push(...said.filter((l) => !/^THREE\.WebGLRenderer: .*Error creating WebGL context/.test(l)));
    assert.ok(said.length > 0, 'refus de la 3D non provoqué');
    await a.click('3D');
    await a.until('3D revenue', "return !!document.querySelector('.pad canvas.ready')", 15000);
    assert.equal((await a.inv('boot')).settings.pad3d, true);
  });
  await test('aucune erreur JavaScript ni requête externe', () => {
    assert.deepEqual(a.logs, []);
    assert.deepEqual(a.requests.filter((u) => !/^(https?:\/\/(tauri|ipc)\.localhost|ipc:|data:|blob:)/.test(u)), []);
  });
  await a.inv('save_settings', { settings: { ...(await a.inv('boot')).settings, logging: true } });
  await test('fermeture normale', async () => {
    // Depuis la vue compacte : sa place est gardée aussi.
    const place = join(a.dir, 'compacte.json');
    rmSync(place, { force: true });
    await a.click('Stick Lab');
    await a.until('bouton', "return !!document.querySelector('[aria-label=\"Vue compacte\"]')");
    await a.click('Vue compacte');
    await a.until('compacte', "return !!document.querySelector('.mini canvas')");
    assert.equal(await a.close(), true);
    assert.equal(existsSync(place), true, 'place de la vue compacte');
    // Le moteur, donc la sortie, s'arrête avant l'affichage, qui peut être lent à se fermer.
    assert.match(readFileSync(join(a.dir, 'vector.log'), 'utf8'), /fermeture demandée\n\d+ fenêtre fermée, moteur arrêté\n\d+ arrêt\n$/);
  });
  await test('relance : profil et réglages conservés, fichier corrompu mis de côté', async () => {
    writeFileSync(join(a.dir, 'profils', 'casse.json'), '{');
    writeFileSync(join(a.dir, 'sortie-active'), '1');
    a = await launch(exe, { data: a.dir, port: 9334 });
    await a.ready();
    const b = await a.inv('boot');
    assert.equal(b.settings.activeProfile, 'mon-r-glage');
    assert.equal(b.settings.accent, '#FFA86B');
    assert.equal((await frame()).mode, 'analysis');
    const n = (await a.inv('notices', { after: 0 })).map((x) => x.text).join(' ');
    assert.match(n, /illisible/);
    assert.match(n, /redémarre en lecture seule/);
    assert.equal(existsSync(join(a.dir, 'sortie-active')), false);
  });
  await test('arrêt brutal : réglages non enregistrés retrouvés, puis abandonnés', async () => {
    const kept = join(a.dir, 'brouillon.json');
    await a.click('Stick Lab');
    await a.until('réglages', "return !!document.querySelector('aside select')");
    await select('aside select', 'octagon');
    await a.until('modifié', "return !!document.querySelector('.dirty')");
    for (let i = 0; i < 60 && !existsSync(kept); i++) await sleep(100);
    assert.equal(existsSync(kept), true);
    // Écouter en B la version enregistrée du même profil ne remplace pas le brouillon.
    const before = (await a.inv('profiles')).find((p) => p.id === 'mon-r-glage');
    await a.inv('apply_draft', { profile: before, dirty: true });
    await sleep(2500);
    a.child.kill(); // sans prévenir, comme une coupure
    await sleep(2000);
    a = await launch(exe, { data: a.dir, port: 9335 });
    await a.until('retrouvé', "return !!document.querySelector('.dirty')");
    await a.until('message', "return document.querySelector('.toasts').innerText.includes('non enregistrés ont été retrouvés')");
    assert.equal((await frame()).mode, 'analysis');
    await a.click('Stick Lab');
    await a.until('réglages', "return !!document.querySelector('aside select')");
    assert.equal(await a.ev("return document.querySelector('aside select').value"), 'octagon');
    assert.equal((await a.inv('profiles')).find((p) => p.id === 'mon-r-glage').left.output.kind, 'diamond');
    await a.click('Abandonner les modifications');
    await a.until('abandonné', "return !document.querySelector('.dirty')");
    for (let i = 0; i < 60 && existsSync(kept); i++) await sleep(100);
    assert.equal(existsSync(kept), false);
    assert.equal(await a.close(), true);
  });
} finally {
  if (a.child.exitCode === null) a.child.kill();
  await a.clean();
}
console.log(failed ? `${failed} échec(s)` : 'Tout est réussi.');
process.exit(failed ? 1 : 0);
