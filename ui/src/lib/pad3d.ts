import {
  ACESFilmicToneMapping, BackSide, BoxGeometry, Color, DirectionalLight, Mesh, MeshBasicMaterial, MeshPhysicalMaterial, Object3D, PerspectiveCamera, PMREMGenerator, Raycaster, Scene, Vector2, Vector3, WebGLRenderer,
} from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import url from '../assets/manette.glb?url';
import type { Pad } from './types';

/** Unités du modèle : 1/400 mm (voir tools/manette3d/construire.py). */
const MM = 400;
const TILT = 0.33; // inclinaison d'un stick en butée, en radians
const PULL = 0.24; // rotation d'une gâchette enfoncée
export type Camera = 'front' | 'top' | 'back';
const VIEWS: Record<Camera, [number, number, number]> = { front: [0, -135, 330], top: [30, 300, 215], back: [0, 40, -355] };

/** Boutons lisibles par XInput. M1 à M6 n'ont pas d'identifiant propre : ils restent immobiles. */
const BUTTON: Record<string, number> = { A: 0x1000, B: 0x2000, X: 0x4000, Y: 0x8000, LB: 0x0100, RB: 0x0200, vue: 0x0020, menu: 0x0010 };

/** Grain du plastique et relief hexagonal des poignées, calculés en millimètres sur la pièce. */
const NOISE = /* glsl */ `
varying vec3 vMm; varying vec3 vObjN;
float h31(vec3 p){ p=fract(p*.1031); p+=dot(p,p.zyx+31.32); return fract((p.x+p.y)*p.z); }
float grain(vec3 p){ vec3 i=floor(p),f=fract(p); f=f*f*(3.-2.*f);
  return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),
             mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z); }
float hexa(vec2 p){ const vec2 s=vec2(1.,1.7320508); vec2 a=mod(p,s)-s*.5, b=mod(p-s*.5,s)-s*.5; vec2 g=dot(a,a)<dot(b,b)?a:b;
  g=abs(g); float d=max(g.x,dot(g,normalize(s))); return smoothstep(.52,.12,d); }
float relief(vec3 p, vec3 w, float grip, float nearGrain, float nearHex){
  float h=0.;
  if(nearGrain>.01) h+=(1.-grip)*nearGrain*.022*grain(p*5.5);
  if(grip>.01&&nearHex>.01){ const float k=.82; h+=grip*nearHex*.13*(w.x*hexa(p.yz*k)+w.y*hexa(p.xz*k)+w.z*hexa(p.xy*k)); }
  return h; }
`;

function skin(m: MeshPhysicalMaterial, kind: 'plastic' | 'logo' | 'plain'): MeshPhysicalMaterial {
  m.vertexColors = true;
  m.customProgramCacheKey = () => `vector-${kind}`;
  m.onBeforeCompile = (s) => {
    s.vertexShader = s.vertexShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vMm; varying vec3 vObjN;')
      .replace('#include <begin_vertex>', `#include <begin_vertex>\nvMm = position / ${MM}.0; vObjN = normal;`);
    s.fragmentShader = s.fragmentShader
      .replace('#include <common>', `#include <common>\n${NOISE}`)
      // Rouge : occlusion. Vert : poignée texturée, ou X sombre du logo.
      .replace('#include <color_fragment>', `float ao = vColor.r; float mask = vColor.g;
        ${kind === 'logo' ? 'diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.012), mask);' : ''}
        ${kind === 'plastic' ? 'diffuseColor.rgb *= mix(1., .8, mask);' : ''}
        diffuseColor.rgb *= mix(.45, 1., ao);`)
      .replace('#include <normal_fragment_maps>', kind !== 'plastic' ? '#include <normal_fragment_maps>' : `#include <normal_fragment_maps>
        { // Le relief s'efface dès qu'il devient plus fin qu'un pixel : pas de scintillement.
          float px = length(fwidth(vMm));
          float ng = 1. - smoothstep(.05, .16, px), nh = 1. - smoothstep(.16, .5, px);
          nh *= smoothstep(.12, .5, dot(normal, normalize(vViewPosition)));
          vec3 on = normalize(vObjN); vec3 w = pow(abs(on), vec3(6.)); w /= w.x + w.y + w.z;
          const float e = .05; float h0 = relief(vMm, w, mask, ng, nh);
          vec3 g = vec3(relief(vMm + vec3(e,0,0), w, mask, ng, nh), relief(vMm + vec3(0,e,0), w, mask, ng, nh), relief(vMm + vec3(0,0,e), w, mask, ng, nh)) - h0;
          g /= e; g -= on * dot(g, on);
          normal = normalize(vNormalMatrix * (on - g)); // tout en repère de la pièce : la matrice contient l'échelle du modèle
        }`)
      .replace('#include <roughnessmap_fragment>', `#include <roughnessmap_fragment>
        ${kind === 'plastic' ? 'roughnessFactor = mix(roughnessFactor, .66, mask);' : ''}`)
      .replace('#include <aomap_fragment>', `reflectedLight.indirectDiffuse *= ao; reflectedLight.indirectSpecular *= ao * ao;
        #ifdef USE_CLEARCOAT
        clearcoatSpecularIndirect *= ao;
        #endif`);
    if (kind === 'plastic') {
      s.vertexShader = s.vertexShader.replace('varying vec3 vObjN;', 'varying vec3 vObjN; varying mat3 vNormalMatrix;').replace('vObjN = normal;', 'vObjN = normal; vNormalMatrix = normalMatrix;');
      s.fragmentShader = s.fragmentShader.replace('varying vec3 vMm;', 'varying mat3 vNormalMatrix; varying vec3 vMm;');
    }
  };
  return m;
}

/** Studio photo : panneaux lumineux sur fond sombre, sans image à télécharger. */
function studio(r: WebGLRenderer): Scene['environment'] {
  const s = new Scene();
  const box = new BoxGeometry();
  const panel = (p: [number, number, number], size: [number, number, number], v: number, tint = 0xffffff): void => {
    const m = new Mesh(box, new MeshBasicMaterial({ color: new Color(tint).multiplyScalar(v) }));
    m.position.set(...p);
    m.scale.set(...size);
    s.add(m);
  };
  const room = new Mesh(box, new MeshBasicMaterial({ color: 0x2c323c, side: BackSide }));
  room.scale.setScalar(20);
  s.add(room);
  panel([-3, 6, 7], [8, 3.5, 0.1], 10);
  panel([0, -4, 9], [10, 2, 0.1], 2.5);
  panel([8, 1, 4], [0.1, 7, 3], 7, 0xdfeaff);
  panel([-8, -1, 3], [0.1, 5, 2], 5, 0xe8f0ff);
  panel([0, -7, 3], [7, 0.1, 2], 2.2);
  panel([0, 4, -8], [14, 6, 0.1], 2.6, 0xdbe6ff);
  panel([0, -5, -8.5], [14, 5, 0.1], 1.4, 0xdbe6ff);
  const pm = new PMREMGenerator(r);
  const t = pm.fromScene(s, 0.03).texture;
  pm.dispose();
  s.traverse((o) => o instanceof Mesh && (o.material as MeshBasicMaterial).dispose());
  box.dispose();
  return t;
}

export class Pad3D {
  private readonly r: WebGLRenderer;
  private readonly scene = new Scene();
  private readonly cam = new PerspectiveCamera(24, 1, 20, 3000);
  private readonly ctl: OrbitControls;
  private readonly part = new Map<string, Object3D>();
  private readonly rest = new Map<string, Vector3>();
  private readonly glow = new Map<string, MeshPhysicalMaterial>();
  private readonly accent = new Color();
  private last = '';
  private dirty = true;
  private travel: { from: Vector3; to: Vector3; t0: number } | null = null;

  /** Lève une erreur si WebGL est indisponible : l'appelant revient alors au dessin 2D. */
  static async create(canvas: HTMLCanvasElement): Promise<Pad3D> {
    const p = new Pad3D(canvas);
    try {
      await p.load();
      return p;
    } catch (e) {
      p.dispose();
      throw e;
    }
  }

  private constructor(private readonly canvas: HTMLCanvasElement) {
    this.r = new WebGLRenderer({ canvas, antialias: true, alpha: true });
    this.r.toneMapping = ACESFilmicToneMapping;
    this.r.toneMappingExposure = 1.45;
    this.scene.environment = studio(this.r);
    const key = new DirectionalLight(0xffffff, 1.1);
    key.position.set(-160, 260, 420);
    this.scene.add(key);
    this.cam.up.set(0, 1, 0);
    this.cam.position.set(...VIEWS.front);
    this.ctl = new OrbitControls(this.cam, canvas);
    this.ctl.target.set(0, 0, -8);
    this.ctl.enablePan = false;
    this.ctl.minDistance = 150;
    this.ctl.maxDistance = 700;
    this.ctl.addEventListener('change', () => (this.dirty = true));
    this.ctl.addEventListener('start', () => (this.travel = null));
  }

  private async load(): Promise<void> {
    const root = (await new GLTFLoader().loadAsync(url)).scene;
    const shared = new Map<string, MeshPhysicalMaterial>();
    const make = (name: string, src: { color: Color; roughness: number; metalness: number }): MeshPhysicalMaterial => {
      const m = new MeshPhysicalMaterial({ color: src.color, roughness: src.roughness, metalness: src.metalness });
      if (name === 'brillant') m.clearcoat = 0.6;
      // Rubans posés à quelques centièmes de millimètre : décalés en profondeur pour ne pas se mêler à la surface.
      if (name === 'marquage' || name === 'etiquette' || name === 'jonc') {
        m.polygonOffset = true;
        m.polygonOffsetFactor = -2;
        m.polygonOffsetUnits = -800;
      }
      if (name === 'jonc') m.roughness = 0.35;
      return skin(m, name === 'plastique' ? 'plastic' : name === 'logo' ? 'logo' : 'plain');
    };
    const moving = new Set([...Object.keys(BUTTON), 'LT', 'RT', 'croix', 'stick-gauche-capuchon', 'stick-droit-capuchon']);
    root.traverse((o) => {
      this.part.set(o.name, o);
      this.rest.set(o.name, o.position.clone());
      if (!(o instanceof Mesh)) return;
      const src = o.material as MeshPhysicalMaterial;
      const name = o.name === 'jonc' ? 'jonc' : src.name;
      let m = shared.get(name);
      if (!m || moving.has(o.name)) {
        m = make(name, src);
        if (moving.has(o.name)) this.glow.set(o.name, m);
        else shared.set(name, m);
      }
      o.material = m;
    });
    const led = shared.get('temoin');
    if (led) this.glow.set('temoin', led);
    this.scene.add(root);
  }

  setAccent(c: string): void {
    this.accent.set(c);
    this.last = '';
    const led = this.glow.get('temoin');
    led?.emissive.copy(this.accent);
    if (led) led.emissiveIntensity = 1.6;
    this.dirty = true;
  }

  /** Change de point de vue, sans animation si elles sont réduites. */
  look(v: Camera, instant: boolean): void {
    const to = new Vector3(...VIEWS[v]);
    if (instant) this.cam.position.copy(to);
    this.travel = instant ? null : { from: this.cam.position.clone(), to, t0: performance.now() };
    this.ctl.update();
    this.dirty = true;
  }

  /** Hors de la page : une rotation commencée ne doit pas continuer sur un canevas sans taille. */
  pause(): void {
    this.ctl.disconnect();
  }
  resume(): void {
    this.ctl.disconnect();
    this.ctl.connect(this.canvas);
    this.look('front', true);
  }

  /** Positionne les pièces. Aucune interpolation : l'image montre l'état reçu. */
  pose(p: Pad): void {
    const k = `${p.left.x},${p.left.y},${p.right.x},${p.right.y},${p.lt},${p.rt},${p.buttons}`;
    if (k === this.last) return;
    this.last = k;
    this.dirty = true;
    const shift = (n: string, y: number, z: number): void => {
      const [o, r] = [this.part.get(n), this.rest.get(n)];
      if (o && r) o.position.set(r.x, r.y + y * MM, r.z + z * MM);
    };
    const light = (n: string, v: number): void => {
      const m = this.glow.get(n);
      m?.emissive.copy(this.accent).multiplyScalar(v * 0.2);
    };
    for (const [n, s, bit] of [['stick-gauche', p.left, 0x40], ['stick-droit', p.right, 0x80]] as const) {
      this.part.get(n)?.rotation.set(-s.y * TILT, s.x * TILT, 0);
      const on = (p.buttons & bit) !== 0;
      shift(n, 0, on ? -0.9 : 0);
      light(`${n}-capuchon`, on ? 1 : 0);
    }
    for (const [n, v] of [['LT', p.lt], ['RT', p.rt]] as const) {
      this.part.get(n)?.rotation.set(-v * PULL, 0, 0);
      light(n, v);
    }
    for (const [n, bit] of Object.entries(BUTTON)) {
      const on = (p.buttons & bit) !== 0;
      if (n === 'LB' || n === 'RB') shift(n, on ? -0.9 : 0, 0);
      else shift(n, 0, on ? -0.9 : 0);
      light(n, on ? 1 : 0);
    }
    const d = (a: number, b: number): number => (p.buttons & a ? 1 : 0) - (p.buttons & b ? 1 : 0);
    this.part.get('croix')?.rotation.set(-d(1, 2) * 0.07, d(8, 4) * 0.07, 0);
    light('croix', p.buttons & 0xf ? 0.6 : 0);
  }

  /** Dessine seulement si quelque chose a changé. */
  render(now: number): void {
    const [w, h] = [this.canvas.clientWidth, this.canvas.clientHeight];
    if (w < 2 || h < 2) return;
    const ratio = Math.min(devicePixelRatio || 1, 2);
    if (this.canvas.width !== Math.floor(w * ratio) || this.canvas.height !== Math.floor(h * ratio)) {
      this.r.setPixelRatio(ratio);
      this.r.setSize(w, h, false);
      this.cam.aspect = w / h;
      // Garde toute la manette dans le cadre, même dans un panneau étroit.
      this.cam.zoom = Math.min(1, w / h / 1.35);
      this.cam.updateProjectionMatrix();
      this.dirty = true;
    }
    if (this.travel) {
      const x = Math.min(1, (now - this.travel.t0) / 450);
      const k = 1 - (1 - x) ** 3;
      const { from, to } = this.travel;
      // Passe par une sphère autour de la manette plutôt qu'au travers.
      const len = from.length() + (to.length() - from.length()) * k;
      const p = from.clone().normalize().lerp(to.clone().normalize(), k);
      if (p.lengthSq() < 0.05) p.x += 0.6;
      this.cam.position.copy(p.normalize().multiplyScalar(len));
      this.ctl.update();
      if (x >= 1) this.travel = null;
      this.dirty = true;
    }
    if (!this.dirty) return;
    this.dirty = false;
    this.r.render(this.scene, this.cam);
  }

  /** Nom de la pièce sous le pointeur. */
  pick(x: number, y: number): string {
    const ray = new Raycaster();
    ray.setFromCamera(new Vector2((x / this.canvas.clientWidth) * 2 - 1, 1 - (y / this.canvas.clientHeight) * 2), this.cam);
    let o: Object3D | null = ray.intersectObject(this.scene, true)[0]?.object ?? null;
    while (o?.parent && o.parent.name !== 'manette' && o.parent.name !== '') o = o.parent;
    return o?.name ?? '';
  }

  dispose(): void {
    this.ctl.dispose();
    this.scene.traverse((o) => {
      if (!(o instanceof Mesh)) return;
      o.geometry.dispose();
      (o.material as MeshPhysicalMaterial).dispose();
    });
    this.scene.environment?.dispose();
    this.r.dispose();
    this.r.forceContextLoss();
  }
}
