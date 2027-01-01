// Pilote la vraie application par le protocole de débogage de WebView2, activé pour ce seul lancement.
import { spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export async function launch(exe, { port = 9333, data, extra = '' } = {}) {
  // Port imposé quand il est fixé hors de ce programme (voir tools/installateur/essai.ps1).
  port = Number(process.env.VECTOR_PORT ?? port);
  const dir = data ?? mkdtempSync(join(tmpdir(), 'vector-e2e-'));
  const child = spawn(exe, [], { env: { ...process.env, VECTOR_DATA: dir, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} ${extra}` }, stdio: 'ignore' });
  const start = Date.now();
  let page;
  let seen = 'port fermé';
  // Le tout premier démarrage de WebView2 sur une machine neuve peut être long : la durée est affichée, pas cachée.
  while (!page && child.exitCode === null && Date.now() - start < 60000) {
    await sleep(150);
    page = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json()).then((l) => {
      seen = JSON.stringify(l.map((t) => [t.type, t.url]));
      return l.find((t) => t.type === 'page' && t.url.includes('tauri'));
    }).catch(() => undefined);
  }
  if (!page) {
    const state = child.exitCode === null ? 'toujours ouverte' : `terminée, code ${child.exitCode}`;
    throw new Error(`Application non joignable après ${Date.now() - start} ms : ${state} (processus ${child.pid}) ; débogage : ${seen}`);
  }
  if (Date.now() - start > 5000) console.log(`info application joignable après ${Date.now() - start} ms`);
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const wait = new Map();
  const logs = [];
  const requests = [];
  ws.onmessage = ({ data: d }) => {
    const m = JSON.parse(d);
    if (m.id) wait.get(m.id)?.(m);
    else if (m.method === 'Runtime.exceptionThrown') logs.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    else if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') logs.push(m.params.args.map((a) => a.value ?? a.description).join(' '));
    else if (m.method === 'Network.requestWillBeSent') requests.push(m.params.request.url);
  };
  const cmd = (method, params = {}) => new Promise((ok, ko) => {
    const n = ++id;
    wait.set(n, (m) => { wait.delete(n); m.error ? ko(new Error(m.error.message)) : ok(m.result); });
    ws.send(JSON.stringify({ id: n, method, params }));
  });
  await cmd('Runtime.enable');
  await cmd('Network.enable');
  const ev = async (js) => {
    const r = await cmd('Runtime.evaluate', { expression: `(async()=>{${js}})()`, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? String(r.exceptionDetails.exception?.value ?? 'erreur'));
    return r.result.value;
  };
  const until = async (what, js, ms = 6000) => {
    const end = Date.now() + ms;
    for (;;) {
      const v = await ev(js);
      if (v) return v;
      if (Date.now() > end) {
        // Ce que la page montrait : un démarrage bloqué, lent ou en erreur ne se corrige pas de la même façon.
        const page = await ev("return document.readyState+' | '+(document.body?.innerText??'').replace(/\\s+/g,' ').slice(0,300)").catch((e) => String(e));
        throw new Error(`Délai dépassé : ${what}\n${page}\n${logs.slice(-3).join('\n')}`);
      }
      await sleep(50);
    }
  };
  /** Interface prête. Une machine ralentie dépasse parfois six secondes : la durée est affichée, pas cachée. */
  const ready = async () => {
    const t = Date.now();
    await until('démarrage', "return !!document.querySelector('.shell')", 20000);
    if (Date.now() - t > 4000) console.log(`info interface prête après ${Date.now() - t} ms`);
  };
  return {
    ready, child, dir, logs, requests, cmd, ev, until,
    inv: (name, args = {}) => ev(`return await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(name)}, ${JSON.stringify(args)})`),
    /** Clique sur le premier élément interactif visible portant ce libellé. */
    click: (label) => ev(`const l=${JSON.stringify(label)};const e=[...document.querySelectorAll('button,summary,[role=button]')].find(b=>b.offsetParent!==null||b instanceof SVGElement?(b.getAttribute('aria-label')===l||b.textContent.trim()===l):false);if(!e)throw new Error('introuvable : '+l);e.dispatchEvent(new MouseEvent('click',{bubbles:true}));`),
    /** Vraies touches : avec le bon code, le navigateur exécute aussi leur action par défaut. */
    key: async (key, code, modifiers = 0) => {
      const vk = { Tab: 9, Enter: 13, Escape: 27, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, F5: 116 }[key] ?? key.toUpperCase().charCodeAt(0);
      for (const type of ['keyDown', 'keyUp']) await cmd('Input.dispatchKeyEvent', { type, key, code, modifiers, windowsVirtualKeyCode: vk, ...(key === 'Enter' && type === 'keyDown' ? { text: '\r' } : {}) });
    },
    size: (width, height, scale = 1) => cmd('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: scale, mobile: false }),
    shot: async (file) => { mkdirSync(join(file, '..'), { recursive: true }); writeFileSync(file, Buffer.from((await cmd('Page.captureScreenshot', { format: 'png' })).data, 'base64')); },
    /** Demande de fermeture normale, sans forcer. */
    askClose: () => spawn('taskkill', ['/PID', String(child.pid)], { stdio: 'ignore' }),
    close: async () => {
      const done = new Promise((r) => child.once('exit', r));
      let asked = 'pas finie';
      spawn('taskkill', ['/PID', String(child.pid)], { stdio: 'ignore' }).once('exit', (c) => (asked = `code ${c} à ${Date.now()}`)); // sans /F : demande de fermeture normale
      const start = Date.now();
      const within = (ms) => Promise.race([done.then(() => true), sleep(ms).then(() => false)]);
      let ok = await within(3000);
      if (!ok) {
        // Lente ou bloquée ? Une confirmation affichée, le journal et la durée finale les distinguent.
        const page = await Promise.race([ev("return (document.querySelector('dialog')?.innerText??'aucune question')+' | modifié : '+!!document.querySelector('.dirty')").catch(String), sleep(1000).then(() => 'page sans réponse')]);
        ok = await within(6000 - (Date.now() - start));
        const late = ok || (await within(20000));
        let log = '';
        try { log = readFileSync(join(dir, 'vector.log'), 'utf8').trim().split('\n').slice(-5).join(' ; '); } catch { /* journal inactif */ }
        console.log(`info fermeture ${late ? 'finie' : 'toujours pas finie'} après ${Date.now() - start} ms, demandée à ${start} (taskkill ${asked}) ; ${page} ; journal : ${log}`);
        if (!late) { child.kill(); await within(5000); }
      }
      ws.close();
      return ok;
    },
    clean: async () => { for (let i = 0; i < 20; i++) { try { rmSync(dir, { recursive: true, force: true }); return; } catch { await sleep(200); } } },
  };
}
