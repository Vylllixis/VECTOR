// Mesure la vraie application, environ une minute et demie. Usage : node e2e/mesures.mjs <vector.exe optimisé>
import { execFileSync } from 'node:child_process';
import { launch, sleep } from './app.mjs';
const a = await launch(process.argv[2], { port: 9344 });
const ps = (s) => JSON.parse(execFileSync('powershell', ['-NoProfile', '-Command', s], { encoding: 'utf8' }) || 'null');
/** VECTOR et ses processus WebView2. */
const tree = () => {
  const all = ps('Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,KernelModeTime,UserModeTime,PrivatePageCount | ConvertTo-Json -Compress');
  const ids = new Set([a.child.pid]);
  for (let n = 0; n !== ids.size; ) { n = ids.size; for (const p of all) if (ids.has(p.ParentProcessId)) ids.add(p.ProcessId); }
  return all.filter((p) => ids.has(p.ProcessId));
};
const cpu = (l) => l.reduce((s, p) => s + (Number(p.KernelModeTime) + Number(p.UserModeTime)) / 1e7, 0);
const mb = (l) => Math.round(l.reduce((s, p) => s + Number(p.PrivatePageCount), 0) / 1048576);
const hwnd = ps(`(Get-Process -Id ${a.child.pid}).MainWindowHandle.ToInt64()`);
const win = (state) => ps(`Add-Type -Name W -Namespace N -MemberDefinition '[DllImport("user32.dll")] public static extern bool ShowWindow(System.IntPtr h,int c); [DllImport("user32.dll")] public static extern bool IsIconic(System.IntPtr h);'; [void][N.W]::ShowWindow([IntPtr]${hwnd},${state}); Start-Sleep -Milliseconds 400; ConvertTo-Json ([N.W]::IsIconic([IntPtr]${hwnd})) -Compress`);
const run = async (name, seconds) => {
  await a.inv('reset_stats');
  const t0 = Date.now(), before = tree();
  await sleep(seconds * 1000);
  const after = tree(), dt = (Date.now() - t0) / 1000;
  const eng = (l) => l.filter((p) => p.ProcessId === a.child.pid);
  const s = await a.inv('stats');
  const f = (x) => (x ? `méd ${x.median.toFixed(1)} P99 ${x.p99.toFixed(1)} max ${x.max.toFixed(0)} µs` : 'aucune');
  console.log(`${name} (${dt.toFixed(0)} s) : cœur logique ${(100 * (cpu(after) - cpu(before)) / dt).toFixed(1)} % dont VECTOR.exe ${(100 * (cpu(eng(after)) - cpu(eng(before))) / dt).toFixed(1)} % ; mémoire privée ${mb(after)} Mo dont VECTOR.exe ${mb(eng(after))} Mo`);
  console.log(`   boucle ${f(s.loopUs)} ; calcul ${f(s.computeUs)} ; lectures ${s.reads}, retards ${s.overruns}`);
};
try {
  await a.until('démarrage', "return !!document.querySelector('.shell')");
  // Sans le focus, l'affichage passe à 30 images/s : la mesure porte sur la pleine cadence.
  await a.cmd('Emulation.setFocusEmulationEnabled', { enabled: true });
  await sleep(1500);
  await run('Analyse, accueil', 8);
  await a.inv('set_mode', { mode: 'simulation' });
  await a.inv('set_signal', { signal: 'rotation', seed: 1 });
  await a.click('Stick Lab');
  await sleep(800);
  const gaps = await a.ev('return await new Promise(r=>{const g=[];let p=performance.now();const f=t=>{const n=performance.now();g.push(n-p);p=n;g.length<800?requestAnimationFrame(f):r(g.sort((x,y)=>x-y))};requestAnimationFrame(f)})');
  console.log(`Affichage Stick Lab : ${(1000 / (gaps.reduce((x, y) => x + y) / gaps.length)).toFixed(0)} images/s, P99 ${gaps[Math.floor(gaps.length * 0.99)].toFixed(1)} ms`);
  await run('Simulation, Stick Lab visible', 10);
  await a.click('Historique');
  await run('Simulation, Historique', 8);
  await a.click('Superposition');
  await a.cmd('Emulation.setFocusEmulationEnabled', { enabled: false });
  await a.ev('document.activeElement?.blur()');
  console.log('Focus réel :', await a.ev('return document.hasFocus()'));
  await run('Simulation, Stick Lab, focus réel', 8);
  await a.cmd('Emulation.setFocusEmulationEnabled', { enabled: true });
  await a.click('Accueil');
  await a.click('3D');
  await a.until('3D', "return !!document.querySelector('canvas.ready')", 15000);
  await sleep(1500);
  await run('Simulation, accueil en 3D animée', 8);
  console.log('Fenêtre réduite :', win(6));
  await sleep(1000);
  await run('Simulation, fenêtre réduite', 10);
  await run('Suite, fenêtre réduite', 10);
  const last = tree();
  console.log('Processus :', last.map((p) => `${p.Name} ${p.ProcessId}<${p.ParentProcessId}`).join(', '));
  const pids = last.map((p) => p.ProcessId).join(',');
  console.log('Connexions distantes :', JSON.stringify(ps(`$c=@(Get-NetTCPConnection -ErrorAction SilentlyContinue | Where-Object { @(${pids}) -contains $_.OwningProcess -and $_.RemoteAddress -notin '127.0.0.1','0.0.0.0','::','::1' } | ForEach-Object { "$((Get-Process -Id $_.OwningProcess).ProcessName) $($_.OwningProcess) -> $($_.RemoteAddress):$($_.RemotePort)" }); ConvertTo-Json @($c) -Compress`)));
} finally {
  win(9);
  console.log('Fermeture normale :', await a.close());
  await a.clean();
}
