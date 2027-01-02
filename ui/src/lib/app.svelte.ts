import { listen } from '@tauri-apps/api/event';
import { tick } from 'svelte';
import { api } from './api';
import { releasePad } from './padkeep';
import { ResponseMap } from './response';
import { look, wear } from './theme';
import { batteryStep } from './battery';
import { stack } from './toasts';
import type { Frame, Mode, Profile, Release, Settings, Side, Signal, StickConfig, StickPreview, SystemInfo, Toast, TrailPoint, TriggerConfig } from './types';

export type Page = 'home' | 'lab' | 'curves' | 'triggers' | 'buttons' | 'calibration' | 'diagnostic' | 'profiles' | 'settings';

const UNDO_MAX = 100;
/** Modifications rapprochées du même réglage : une seule étape d'annulation. */
const COALESCE_MS = 600;
export const TRAIL_MAX = 12000; // cinq secondes d'historique à 2 000 Hz

export const errorText = (e: unknown): string => (Array.isArray(e) ? e.join('\n') : String(e));

class AppState {
  ready = $state(false);
  fatal = $state('');
  version = $state('');
  page = $state<Page>('home');
  side = $state<Side>('left');
  signal = $state<Signal>('tour');
  profiles = $state.raw<Profile[]>([]);
  settings = $state.raw<Settings>({ version: 1, activeProfile: 'native', compareProfile: null, rateHz: 1000, theme: 'vector', accent: '#54D6FF', motion: 'system', sidebarCollapsed: false, logging: false, autoProfiles: false, rules: [], pad3d: false, updates: true, hidePad: true, rumble: true, seenVersion: '' });
  /** Profil actif avec les modifications en cours. */
  draft = $state.raw<Profile>(null as unknown as Profile);
  defaults = $state.raw<{ stick: StickConfig; trigger: TriggerConfig }>(null as unknown as { stick: StickConfig; trigger: TriggerConfig });
  errors = $state.raw<string[]>([]);
  toasts = $state<Toast[]>([]);
  system = $state.raw<SystemInfo | null>(null);
  /** Charge de la manette lue, de 0 à 3. Absente : filaire, ou non communiquée. */
  battery = $state<number | null>(null);
  /** Batterie faible déjà signalée. */
  batterySaid = false;
  previews = $state.raw<Record<Side, StickPreview | null>>({ left: null, right: null });
  private comparePreviews = $state.raw<Record<Side, StickPreview> | null>(null);
  comparePreview = $derived(this.comparePreviews?.[this.side] ?? null);
  private compareTurn = 0;
  private compared: Profile | null = null;
  /** Carte de réponse du stick affiché, pour le réglage que le moteur applique (B compris). */
  map = $state.raw<ResponseMap | null>(null);
  private mapTurn = 0;
  /** Dernier brouillon pris par le moteur : pendant un refus, c'est lui qui agit encore. */
  private accepted: Profile | null = null;
  /** Vrai pendant l'écoute du profil B. */
  listeningB = $state(false);
  hotkey = $state(false);
  /** Fermeture demandée avec un brouillon non enregistré. */
  closing = $state(false);
  /** Fenêtre réduite. `document.hidden` reste faux dans WebView2. */
  minimized = $state(false);
  /** Emplacement choisi pour la lecture, −1 pour automatique. */
  slot = $state(-1);
  reducedMotion = $state(false);
  /** Accent affiché, ajusté au thème. */
  accent = $state('#54D6FF');

  /** Dernier état affichable, rafraîchi au plus 15 fois par seconde pour les textes. */
  view = $state.raw<Frame | null>(null);
  mode = $derived<Mode>(this.view?.mode ?? 'analysis');

  private undoStack = $state.raw<Profile[]>([]);
  private redoStack = $state.raw<Profile[]>([]);
  private lastKey = '';
  private lastEdit = 0;
  private sending: Promise<void> | null = null;
  private pending = false;
  /** Dernier brouillon envoyé au moteur. */
  private sent: Profile | null = null;
  private toastId = 0;

  active = $derived(this.profiles.find((p) => p.id === this.settings.activeProfile));
  dirty = $derived(!!this.draft && !!this.active && JSON.stringify(this.draft) !== JSON.stringify(this.active));
  /** Profil B choisi par la personne. Le profil actif ne se compare pas à lui-même : « Avant » s'en charge. */
  chosenB = $derived(this.profiles.find((p) => p.id === this.settings.compareProfile && p.id !== this.settings.activeProfile) ?? null);
  /** À comparer au brouillon : le profil B, sinon la version enregistrée tant qu'elle diffère. */
  compare = $derived(this.chosenB ?? (this.dirty ? (this.active ?? null) : null));
  /** Manette branchée que XInput ne voit pas : elle n'est pas lisible, mais elle n'est pas absente. */
  unread = $derived(this.view?.connected || this.system?.slots.some((s) => s.slot !== this.view?.virtualSlot) ? undefined : this.system?.devices.find((d) => !d.xinput));
  /** XInput ne relie pas un emplacement à un appareil : le nom n'est affiché que s'il est sans ambiguïté. */
  padName = $derived.by(() => {
    const d = this.system?.devices.filter((x) => x.xinput) ?? [];
    return d.length === 1 && d[0] ? d[0].name : 'Manette XInput';
  });
  /** Modèle de la manette lue, ou `null` si plusieurs sont branchées. Pendant la sortie, celle de VECTOR (045e:028e) ne compte pas. */
  padModel = $derived.by((): string | null => {
    const d = this.system?.devices.filter((x) => x.xinput) ?? [];
    const own = this.mode === 'output' ? d.findIndex((x) => x.vid === 0x045e && x.pid === 0x028e) : -1;
    const real = d.filter((_, i) => i !== own);
    return real.length === 1 && real[0] ? real[0].name : null;
  });
  /** Pourquoi aucune manette n'est lue, avec l'action qui débloque la situation. */
  absent = $derived.by((): { title: string; text: string; act?: { label: string; slot: number } } | null => {
    if (!this.view || this.view.connected) return null;
    if (this.view.halted) return { title: 'Moteur arrêté', text: 'Erreur interne : plus rien n’est lu. Page Diagnostic : Exporter, puis redémarrez VECTOR.' };
    if (this.unread) return { title: 'Manette illisible', text: 'Manette branchée, mais dans un mode que VECTOR ne lit pas : il faut le mode Xbox (XInput).' };
    const other = this.system?.slots.find((s) => s.slot !== this.view?.virtualSlot && s.slot !== this.slot);
    if (this.slot >= 0)
      return {
        title: 'Aucune manette',
        text: `Aucune manette sur l’emplacement ${this.slot + 1}, le seul que VECTOR surveille.${other ? ` Une manette est branchée sur l’emplacement ${other.slot + 1}.` : ''}`,
        act: { label: 'Chercher partout', slot: -1 },
      };
    // Pendant la sortie, le moteur ne change pas de manette seul.
    const aside = this.view.aside;
    if (aside !== null)
      return {
        title: 'Autre manette branchée',
        text: `Votre manette n’est plus là, et une autre est visible sur l’emplacement ${aside + 1} : ce peut être celle d’un autre outil (Steam Input, DS4Windows). Si vous la choisissez, VECTOR ne lira plus que cet emplacement.`,
        act: { label: 'Utiliser celle-ci', slot: aside },
      };
    if (other && this.mode !== 'output') return { title: 'Manette détectée', text: 'Manette détectée, connexion en cours.' };
    return { title: 'Aucune manette', text: `Aucune manette détectée : branchez-la, VECTOR la trouvera seul.${this.system?.hidhide === 'running' ? ' Déjà branchée ? HidHide la cache peut-être à VECTOR : ajoutez VECTOR.exe dans son onglet Applications.' : ''}` };
  });
  /** Raison de la dernière coupure de la sortie, jusqu'à la prochaine activation. */
  stopped = $state('');
  /** Version plus récente trouvée, et avancement du téléchargement en cours. */
  update = $state<Release | null>(null);
  updateProgress = $state<number | null>(null);
  locked = $derived(this.draft?.id === 'native');
  canUndo = $derived(this.undoStack.length > 0);
  canRedo = $derived(this.redoStack.length > 0);
  stick = $derived(this.draft?.[this.side]);

  async boot(): Promise<void> {
    try {
      // À l'écoute avant la première lecture : un profil activé pendant le démarrage ne doit pas être manqué.
      let missed = false;
      await listen('profile-changed', () => (this.ready ? void this.follow() : (missed = true)));
      const b = await api.boot();
      this.version = b.version;
      this.settings = b.settings;
      this.profiles = b.profiles;
      this.hotkey = b.hotkey;
      this.defaults = { stick: b.defaultStick, trigger: b.defaultTrigger };
      const p = b.profiles.find((q) => q.id === b.settings.activeProfile) ?? b.profiles[0];
      if (!p) throw new Error('Aucun profil disponible.');
      this.draft = b.draft?.id === p.id ? b.draft : p;
      this.accepted = this.draft;
      for (const q of ['(prefers-reduced-motion: reduce)', '(prefers-color-scheme: light)']) matchMedia(q).addEventListener('change', () => this.applyLook());
      this.applyLook();
      await this.refreshPreviews();
      await api.setSignal(this.signal, 1);
      this.ready = true;
      await listen('confirm-close', () => (this.closing = true));
      await listen<number>('update-progress', (e) => {
        if (this.updateProgress !== null) this.updateProgress = e.payload;
      });
      // Silencieux : sans connexion, VECTOR fonctionne comme avant.
      if (this.settings.updates) void this.findUpdate().catch(() => undefined);
      if (this.dirty) {
        await this.push();
        this.toast('warn', 'Des réglages non enregistrés ont été retrouvés. Enregistrez-les ou abandonnez-les avec les boutons du haut.');
      }
      if (missed) await this.follow();
      void this.refreshSystem();
    } catch (e) {
      this.fatal = errorText(e);
    }
  }

  /** Demande à GitHub la dernière version. Vrai si elle est plus récente. */
  async findUpdate(): Promise<boolean> {
    this.update = await api.checkUpdate();
    return this.update !== null;
  }
  async installUpdate(): Promise<void> {
    // Un échec précédent, affiché dans le dialogue, ne concerne plus cet essai.
    for (const t of this.toasts.filter((t) => t.level === 'error')) this.dismiss(t.id);
    this.updateProgress = 0;
    try {
      if (await api.installUpdate()) return; // VECTOR se ferme
    } catch (e) {
      const text = errorText(e);
      this.toast(text.startsWith('Mise à jour annulée') ? 'info' : 'error', text);
      // La version a pu être remplacée ou retirée : la fenêtre ne doit plus proposer l'ancienne.
      this.update = await api.foundUpdate().catch(() => this.update);
    }
    this.updateProgress = null;
  }
  async cancelUpdate(): Promise<void> {
    await this.run(() => api.cancelUpdate());
  }

  applyLook(): void {
    const s = this.settings;
    this.reducedMotion = s.motion === 'reduced' || (s.motion === 'system' && matchMedia('(prefers-reduced-motion: reduce)').matches);
    const root = document.documentElement;
    root.dataset.motion = this.reducedMotion ? 'reduced' : 'full';
    const worn = look(s.theme, s.accent, matchMedia('(prefers-color-scheme: light)').matches);
    wear(worn);
    this.accent = worn.accent;
  }

  toast(level: Toast['level'], text: string): void {
    const id = ++this.toastId;
    this.toasts = stack(this.toasts, { id, level, text });
    this.expireAfter(id, level, Math.max(level === 'error' ? 30000 : level === 'warn' ? 9000 : 5000, Math.min(text.length * 75, 30000)));
  }
  /** Le délai recommence au retour dans VECTOR : un message arrivé pendant un jeu n'a pas été lu. */
  private expireAfter(id: number, level: Toast['level'], ms: number): void {
    const later = (): void => addEventListener('focus', () => this.expireAfter(id, level, ms), { once: true });
    // La vue compacte reste sous les yeux pendant le jeu : une simple information ne doit pas y cacher le stick.
    const read = (): boolean => document.hasFocus() || (this.mini && (level === 'ok' || level === 'info'));
    if (!read()) return later();
    setTimeout(() => (read() ? this.expire(id) : later()), ms);
  }
  /** Un message survolé, ou parcouru au clavier, attend la fin de sa lecture. */
  private expire(id: number): void {
    if (document.querySelector('.toasts')?.matches(':hover, :focus-within')) setTimeout(() => this.expire(id), 2000);
    else this.dismiss(id);
  }
  dismiss(id: number): void {
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }
  /** Exécute une action et montre l'erreur éventuelle. Renvoie undefined en cas d'échec. */
  async run<T>(f: () => Promise<T>): Promise<T | undefined> {
    try {
      return await f();
    } catch (e) {
      this.toast('error', errorText(e));
      return undefined;
    }
  }

  /** Vue compacte, devant les autres fenêtres. Jamais au lancement. */
  mini = $state(false);
  /** Même valeur, hors de Svelte : une page qui se ferme y lirait encore l'ancien état de `mini`. */
  miniNow = false;
  private idleSaid = false;
  async setMini(on: boolean): Promise<void> {
    // Après un refus, Rust a remis la fenêtre complète.
    this.miniNow = (await this.run(async () => (await api.setMini(on), on))) ?? false;
    this.mini = this.miniNow;
  }

  async refreshSystem(): Promise<void> {
    this.setSystem(await this.run(() => api.systemInfo()));
  }
  /** Relecture périodique : un échec passager ne mérite pas de message. */
  async watchSystem(): Promise<void> {
    this.setSystem(await api.systemInfo().catch(() => undefined));
  }
  async watchBattery(): Promise<void> {
    const now = await api.battery().catch(() => null);
    const { said, alert } = batteryStep(this.batterySaid, now);
    this.batterySaid = said;
    if (alert) this.toast('warn', 'La batterie de la manette est faible. Branchez-la avant de jouer : si elle s’éteint, le jeu ne reçoit plus vos gestes.');
    this.battery = now;
  }
  private setSystem(s: SystemInfo | undefined): void {
    if (!s) return;
    const had = this.system?.slots.length ?? 0;
    this.system = s;
    if (this.mode === 'simulation' && !had && s.slots.length) this.toast('ok', 'Manette détectée. Quittez la simulation pour l’utiliser.');
  }

  /** Modifie le brouillon. `key` regroupe les petites variations d'un même réglage. */
  edit(key: string, f: (p: Profile) => void): void {
    const next = structuredClone(this.draft);
    f(next);
    // Sans effet : ni étape d'annulation vide, ni « Rétablir » effacé.
    if (JSON.stringify(next) === JSON.stringify(this.draft)) return;
    const now = performance.now();
    if (key !== this.lastKey || now - this.lastEdit > COALESCE_MS) {
      this.undoStack = [...this.undoStack.slice(-UNDO_MAX + 1), this.draft];
    }
    this.lastKey = key;
    this.lastEdit = now;
    this.redoStack = [];
    this.setDraft(next);
  }
  editStick(key: string, f: (s: StickConfig) => void): void {
    const side = this.side;
    this.edit(`${side}.${key}`, (p) => f(p[side]));
  }
  undo(): void {
    const p = this.undoStack.at(-1);
    if (!p) return;
    this.undoStack = this.undoStack.slice(0, -1);
    this.redoStack = [...this.redoStack, this.draft];
    this.lastKey = '';
    this.setDraft(p);
  }
  redo(): void {
    const p = this.redoStack.at(-1);
    if (!p) return;
    this.redoStack = this.redoStack.slice(0, -1);
    this.undoStack = [...this.undoStack, this.draft];
    this.lastKey = '';
    this.setDraft(p);
  }
  discard(): void {
    const p = this.active;
    if (p) this.edit('annuler', (d) => Object.assign(d, structuredClone(p)));
  }
  copySide(to: Side): void {
    const from: Side = to === 'left' ? 'right' : 'left';
    // Le centre corrige un défaut propre à chaque stick : copié, il décalerait l'autre.
    this.edit(`copie.${to}`, (p) => (p[to] = { ...structuredClone(p[from]), center: p[to].center }));
    this.toast('ok', `${to === 'right' ? 'Réglages du stick gauche copiés vers le droit' : 'Réglages du stick droit copiés vers le gauche'}, sauf le centre, propre à chaque stick.`);
  }

  private setDraft(p: Profile): void {
    // Annuler après un enregistrement ne ramène pas l'ancienne date : elle dit de quelle version part le brouillon.
    this.draft = { ...p, updatedAt: this.active?.updatedAt ?? p.updatedAt };
    this.listeningB = false;
    void this.push();
  }

  /** Envoie toujours le dernier état, avec une seule requête en vol. */
  private push(): Promise<void> {
    this.pending = true;
    return (this.sending ??= this.drain().finally(() => (this.sending = null)));
  }
  /** Attend la réponse du moteur au dernier réglage : `errors` le décrit alors vraiment. */
  async settled(): Promise<void> {
    await this.sending;
  }
  private async drain(): Promise<void> {
    do {
      this.pending = false;
      if (!this.compare) this.listeningB = false; // plus rien à écouter
      // Seul chemin vers le moteur : le profil B passe aussi par ici, sinon un envoi en cours l'effacerait.
      // Un réglage encore en attente part d'abord : la copie de secours doit contenir le dernier.
      const b = this.listeningB && this.sent === this.draft ? this.compare : null;
      if (this.listeningB && !b) this.pending = true;
      if (!b) this.sent = this.draft;
      try {
        await api.applyDraft(b ?? this.draft, this.dirty || this.typing);
        if (!b) {
          this.errors = [];
          this.accepted = this.sent;
        }
      } catch (e) {
        const list = Array.isArray(e) ? (e as string[]) : [errorText(e)];
        if (b) {
          this.listeningB = false;
          this.toast('error', list.join(' '));
        } else this.errors = list;
      }
      await this.refreshPreviews();
    } while (this.pending);
  }

  async refreshPreviews(): Promise<void> {
    const r = await this.run(() => Promise.all([api.previewStick(this.draft.left), api.previewStick(this.draft.right)]));
    if (r) this.previews = { left: r[0], right: r[1] };
    await this.refreshCompare();
  }
  async refreshCompare(): Promise<void> {
    const turn = ++this.compareTurn;
    const c = this.compare;
    if (c && c === this.compared) return; // même version qu'au réglage précédent
    this.compared = null;
    const r = c ? await this.run(() => Promise.all([api.previewStick(c.left), api.previewStick(c.right)])) : null;
    if (turn !== this.compareTurn) return;
    this.comparePreviews = r ? { left: r[0], right: r[1] } : null;
    if (r) this.compared = c;
  }

  /** Demande la carte de ce qui agit : pendant un refus, le dernier réglage accepté, comme le moteur. */
  async refreshMap(): Promise<void> {
    const turn = ++this.mapTurn;
    const p = (this.listeningB && this.compare) || (this.errors.length && this.accepted) || this.draft;
    const buf = await api.response(p[this.side]).catch(() => null);
    if (buf && turn === this.mapTurn) this.map = new ResponseMap(buf);
  }

  /** Une opération sur les profils à la fois : un double clic ne la lance pas deux fois. */
  private busy: Promise<unknown> | null = null;
  async once<T>(f: () => Promise<T>): Promise<T | undefined> {
    if (this.busy) return undefined;
    const run = f();
    this.busy = run.catch(() => {});
    try {
      return await run;
    } finally {
      this.busy = null;
    }
  }

  /** Une valeur est tapée sans être validée : fermer VECTOR la perdrait, comme un réglage non enregistré. */
  private typing = false;
  setTyping(on: boolean): void {
    if (on === this.typing) return;
    this.typing = on;
    void this.push();
  }

  async save(): Promise<void> {
    // Réglage changé puis enregistré pendant l'écriture précédente : il passe à son tour.
    while (this.busy) await this.busy;
    if (this.dirty && !this.locked) await this.once(() => this.writeDraft());
  }
  private async writeDraft(): Promise<void> {
    const sent = this.draft;
    const p = await this.run(() => api.saveProfile(sent));
    if (!p) return;
    this.profiles = this.profiles.map((q) => (q.id === p.id ? p : q));
    this.lastKey = ''; // Annuler revient d'abord à cette version, pas à une plus ancienne
    // Un réglage a pu bouger pendant l'écriture : il reste dans le brouillon, à enregistrer.
    if (this.draft === sent) {
      this.draft = p;
      this.listeningB = false; // l'enregistrement a remis le profil actif dans le moteur
      void this.push(); // un envoi parti avant la réponse a pu signaler un brouillon
    } else this.setDraft(this.draft);
    // Une fois par lancement : on croirait sinon ses réglages actifs en jeu.
    const idle = this.mode !== 'output' && !this.idleSaid ? ' La sortie est inactive : les jeux ne reçoivent pas ces réglages.' : '';
    this.idleSaid ||= idle !== '';
    this.toast('ok', `Profil « ${p.name} » enregistré.${idle}`);
  }
  /** Enregistre le brouillon sous un nouveau nom et l'active. */
  async saveAs(name: string): Promise<Profile | undefined> {
    // La note d'un profil fourni le décrit, lui : elle ne suit pas des réglages modifiés.
    const p = await this.run(() => api.saveAs({ ...this.draft, description: this.draft.builtin ? '' : this.draft.description }, name));
    if (!p) return undefined;
    this.profiles = await api.profiles();
    await this.activate(p.id);
    return p;
  }

  /** Profil demandé pendant que des réglages attendent : la question est posée avant d'y passer. */
  wanted = $state<string | null>(null);
  async choose(id: string): Promise<void> {
    if (this.dirty) this.wanted = id;
    else await this.activate(id);
  }
  async activate(id: string): Promise<void> {
    const before = this.draft;
    const p = await this.run(() => api.activate(id));
    if (!p) return;
    // Réponse lente, réglage touché entre-temps : l'écraser le perdrait sans un mot.
    if (this.draft !== before && this.dirty && (await this.keepMine())) return;
    await this.adopt(p);
  }
  /** Le profil actif a changé pendant qu'un réglage bougeait : son profil reprend la main. Faux si c'est impossible. */
  private async keepMine(): Promise<boolean> {
    const mine = this.draft.id;
    if (!(await this.run(() => api.activate(mine)))) return false;
    await this.saveSettings({ compareProfile: this.settings.compareProfile }); // l'échange a pu le changer
    this.toast('warn', 'Le changement de profil n’a pas été gardé : vous étiez en train de modifier un réglage.');
    await this.push();
    return true;
  }
  private async adopt(p: Profile): Promise<void> {
    this.settings = { ...this.settings, activeProfile: p.id };
    this.profiles = this.profiles.some((q) => q.id === p.id) ? this.profiles.map((q) => (q.id === p.id ? p : q)) : [...this.profiles, p];
    this.draft = p;
    this.accepted = p;
    this.errors = [];
    this.undoStack = [];
    this.redoStack = [];
    this.lastKey = '';
    this.listeningB = false;
    await this.push(); // un envoi parti avant le changement a pu laisser l'ancien réglage au moteur
  }
  /** Relit ensemble la liste et le profil actif : lus séparément, ils pourraient ne plus se correspondre. */
  async reload(): Promise<void> {
    await this.take(await api.boot());
  }
  private async take(b: Awaited<ReturnType<typeof api.boot>>): Promise<void> {
    this.profiles = b.profiles;
    const p = b.profiles.find((q) => q.id === b.settings.activeProfile) ?? b.profiles[0];
    if (p) await this.adopt(p);
  }
  /** Un programme associé ou Ctrl+Alt+F11 a changé le profil actif. */
  private async follow(): Promise<void> {
    const b = await this.run(() => api.boot());
    if (!b) return;
    // Un réglage touché au même instant ne se perd pas : son profil reprend la main. Vérifié après l'attente.
    if ((this.dirty || this.typing) && (await this.keepMine())) return;
    this.settings = { ...this.settings, compareProfile: b.settings.compareProfile };
    const same = b.profiles.find((q) => q.id === b.settings.activeProfile);
    if (same && !this.dirty && JSON.stringify(same) === JSON.stringify(this.draft)) {
      // Ce profil était déjà le bon : Ctrl+Z garde ses étapes.
      this.listeningB = false;
      await this.push();
    } else await this.take(b);
    await this.refreshCompare();
  }
  /** Le profil actif vient d'être supprimé : paramètres, liste et réglages changent ensemble. */
  reloadAll(): Promise<void> {
    const turn = this.saving.then(async () => {
      const b = await api.boot();
      // Le profil actif change avec le brouillon, dans `take` : sinon l'ancien brouillon passerait pour un réglage modifié.
      this.settings = { ...b.settings, activeProfile: this.settings.activeProfile };
      await this.take(b);
    });
    this.saving = turn.catch(() => {});
    return turn;
  }
  /** Relit les paramètres modifiés côté Rust, à leur tour parmi les enregistrements. */
  syncSettings(): Promise<void> {
    const turn = this.saving.then(async () => {
      this.settings = (await api.boot()).settings;
    });
    this.saving = turn.catch(() => {});
    return turn;
  }

  /** Un enregistrement à la fois : chacun contient tous les paramètres, deux envois croisés en perdraient un. */
  private saving: Promise<unknown> = Promise.resolve();
  /** `change` peut être une fonction : elle part alors des paramètres à jour, à son tour d'écriture. */
  saveSettings(change: Partial<Settings> | ((s: Settings) => Partial<Settings>)): Promise<boolean> {
    const turn = this.saving.then(() => this.writeSettings(typeof change === 'function' ? change(this.settings) : change));
    this.saving = turn.catch(() => {});
    return turn;
  }
  private async writeSettings(change: Partial<Settings>): Promise<boolean> {
    if ('compareProfile' in change) await this.leaveB();
    const ok = await this.run(async () => {
      await api.saveSettings({ ...this.settings, ...change });
      return true;
    });
    if (ok) {
      this.settings = { ...this.settings, ...change }; // le profil actif a pu changer pendant l'écriture
      this.applyLook();
      if (change.pad3d === false) void tick().then(releasePad); // après le retrait de la vue
      if ('compareProfile' in change) await this.refreshCompare();
    }
    return !!ok;
  }

  async chooseSlot(v: number): Promise<void> {
    this.slot = v;
    await this.run(() => api.selectSlot(v < 0 ? null : v));
  }

  /** Vrai si le moteur a changé de mode. `quiet` tait l'échec d'une activation que la personne vient d'annuler. */
  async setMode(m: Mode, quiet = (): boolean => false): Promise<boolean> {
    const ok = await api.setMode(m).then(() => true, (e: unknown) => {
      if (!quiet()) this.toast('error', errorText(e));
      return false;
    });
    if (ok && m === 'output') this.stopped = '';
    void this.refreshSystem();
    return ok;
  }
  async stop(): Promise<void> {
    await this.run(() => api.emergencyStop());
  }

  /** Rend le brouillon au moteur si le profil B était à l'écoute. */
  async leaveB(): Promise<void> {
    if (!this.listeningB) return;
    this.listeningB = false;
    await this.push();
  }

  /** Bascule A/B : fait entendre le profil B au moteur sans toucher au brouillon. */
  async toggleAB(): Promise<void> {
    if (!this.compare) return;
    this.listeningB = !this.listeningB;
    await this.push();
  }
}

export const app = new AppState();

/** Données temps réel hors réactivité : les graphiques les lisent à chaque image. */
export const live: { frame: Frame | null; trail: TrailPoint[]; frozen: boolean } = { frame: null, trail: [], frozen: false };
type Painter = (now: number) => void;
const painters = new Set<Painter>();
export function onFrame(p: Painter): () => void {
  painters.add(p);
  return () => painters.delete(p);
}
export function clearTrail(): void {
  live.trail = [];
}

let since = 0;
let lastSide: Side = 'left';
let busy = false;
let lastView = 0;
let lastNotice = 0;

async function pull(): Promise<void> {
  busy = true;
  try {
    const side = app.side;
    if (side !== lastSide) {
      lastSide = side;
      since = 0;
      live.trail = [];
    }
    const f = await api.frame(side, since, 1000);
    if (side !== app.side) return;
    if (f.seq < since || (live.frame && f.mode !== live.frame.mode)) live.trail = [];
    since = f.seq;
    if (f.trail.length) {
      for (const p of f.trail) live.trail.push(p);
      if (live.trail.length > TRAIL_MAX * 1.25) live.trail = live.trail.slice(-TRAIL_MAX);
    }
    live.frame = f;
    const now = performance.now();
    if (now - lastView > 66 || f.mode !== app.view?.mode || f.connected !== app.view?.connected) {
      if (app.view && f.connected !== app.view.connected) void app.refreshSystem();
      // Autre manette ou autre mode : le niveau affiché ne serait plus le sien.
      if (f.slot !== null && app.view && app.view.slot !== null && f.slot !== app.view.slot) app.batterySaid = false;
      if (f.connected !== app.view?.connected || f.slot !== app.view?.slot || f.mode !== app.view?.mode) void app.watchBattery();
      lastView = now;
      app.view = f;
    }
    if (f.noticeId > lastNotice) {
      const list = await api.notices(lastNotice);
      lastNotice = f.noticeId;
      for (const n of list) {
        app.toast(n.level, n.text);
        if (n.stopped) app.stopped = n.text;
      }
    }
  } finally {
    busy = false;
  }
}

/** Sans nouvelle entrée ni action de l'utilisateur, 30 images par seconde suffisent. */
const IDLE_AFTER_MS = 500;
const IDLE_PERIOD_MS = 33;

/** Cadencée par l'écran, suspendue quand la fenêtre est réduite : le moteur continue seul. */
export function startLoop(): void {
  let active = performance.now();
  let lastSeq = -1;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let image = 0;
  /** Une seule image en attente, quoi qu'il arrive : jamais deux boucles. */
  const schedule = (ms: number): void => {
    clearTimeout(timer);
    cancelAnimationFrame(image);
    timer = undefined;
    if (ms) timer = setTimeout(() => schedule(0), ms);
    else image = requestAnimationFrame(step);
  };
  const step = (now: number): void => {
    if (app.minimized) return;
    if (live.frame && live.frame.seq !== lastSeq) {
      lastSeq = live.frame.seq;
      active = now;
    }
    // Un mouvement arrivé pendant le ralenti s'affiche dès l'image suivante.
    const fresh = (): void => {
      if (timer && !app.minimized && document.hasFocus() && live.frame?.seq !== lastSeq) schedule(0);
    };
    if (!busy) pull().then(fresh, (e: unknown) => console.error(e));
    for (const p of painters) {
      try {
        p(now);
      } catch (e) {
        console.error(e); // un dessin en échec n'arrête pas les autres
      }
    }
    // Un jeu au premier plan passe avant l'affichage de VECTOR : même l'écran n'est plus suivi entre deux images.
    schedule(now - active < IDLE_AFTER_MS && document.hasFocus() ? 0 : IDLE_PERIOD_MS - 8);
  };
  const wake = (): void => {
    active = performance.now();
    if (timer && !app.minimized && document.hasFocus()) schedule(0);
  };
  for (const e of ['pointermove', 'pointerdown', 'keydown', 'wheel', 'resize', 'focus']) addEventListener(e, wake, { passive: true });
  void listen<boolean>('minimized', (e) => {
    app.minimized = e.payload;
    if (!e.payload) schedule(0);
  });
  // Sans manette lue, Windows est interrogé régulièrement : un branchement doit se voir.
  setInterval(() => {
    // Cette relecture passe par le fil qui lit la manette : ni pendant la sortie, ni sur Diagnostic, qui le mesure.
    const listed = app.page === 'settings' && app.mode !== 'output';
    if (app.ready && !app.minimized && (!app.view?.connected || app.mode === 'simulation' || listed)) void app.watchSystem();
  }, 3000);
  // Mêmes limites, et pas sur Boutons, qui chronomètre les appuis. Pendant la sortie, le niveau n'est plus affiché.
  setInterval(() => {
    if (app.ready && !app.minimized && app.view?.connected && app.mode !== 'output' && app.mode !== 'simulation' && app.page !== 'diagnostic' && app.page !== 'buttons') void app.watchBattery();
  }, 60000);
  schedule(0);
}
