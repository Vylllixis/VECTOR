import type { CalibStep, CurveKind, DeadzoneMode, Mode, ShapeKind, Side, Signal } from './types';

export const MODES: { id: Mode; label: string; hint: string }[] = [
  { id: 'analysis', label: 'Analyse', hint: 'Lecture seule, sans transformation' },
  { id: 'preview', label: 'Prévisualisation', hint: 'Calcule la sortie sans rien transmettre' },
  { id: 'simulation', label: 'Simulation', hint: 'Signaux de test, sans manette' },
];
export const MODE_LABEL: Record<Mode, string> = { analysis: 'Analyse', preview: 'Prévisualisation', simulation: 'Simulation', output: 'Sortie active' };
export const SIDE_LABEL: Record<Side, string> = { left: 'Stick gauche', right: 'Stick droit' };

export const SHAPES: { id: ShapeKind; label: string; hint: string }[] = [
  { id: 'native', label: 'Native', hint: 'Garde le contour d’entrée' },
  { id: 'circle', label: 'Cercle', hint: 'Même distance dans toutes les directions' },
  { id: 'hybrid', label: 'Cercle–carré', hint: 'Transition continue' },
  { id: 'square', label: 'Carré', hint: 'Diagonales jusqu’à (1 ; 1)' },
  { id: 'roundedSquare', label: 'Carré arrondi', hint: 'Coins au rayon réglable' },
  { id: 'octagon', label: 'Octogone', hint: 'Huit côtés' },
  { id: 'diamond', label: 'Losange', hint: 'Diagonales réduites à 0,5 par axe' },
  { id: 'ellipse', label: 'Ellipse', hint: 'Largeur et hauteur séparées' },
  { id: 'superellipse', label: 'Superellipse', hint: 'Exposant réglable' },
  { id: 'free', label: 'Forme libre', hint: 'Rayon par angle' },
];
export const CURVES: { id: CurveKind; label: string; hint: string }[] = [
  { id: 'linear', label: 'Linéaire', hint: 'Sortie proportionnelle à la course' },
  { id: 'progressive', label: 'Progressive', hint: 'Douce au centre, vive en fin de course' },
  { id: 'aggressive', label: 'Agressive', hint: 'Très vive dès le centre' },
  { id: 's', label: 'En S', hint: 'Douce aux deux extrémités' },
  { id: 'quadratic', label: 'Quadratique', hint: 'Mélange avec x²' },
  { id: 'cubic', label: 'Cubique', hint: 'Mélange avec x³' },
  { id: 'exponential', label: 'Exponentielle', hint: 'Départ très lent' },
  { id: 'logarithmic', label: 'Logarithmique', hint: 'Départ très rapide' },
  { id: 'points', label: 'Points libres', hint: 'Votre courbe, point par point' },
  { id: 'bezier', label: 'Bézier', hint: 'Deux poignées' },
];
export const DEADZONES: { id: DeadzoneMode; label: string; hint: string }[] = [
  { id: 'none', label: 'Aucune', hint: 'Pas de zone morte intérieure' },
  { id: 'radial', label: 'Radiale', hint: 'Disque ou ellipse, direction préservée' },
  { id: 'axial', label: 'Axiale (croix)', hint: 'Chaque axe séparément : une croix cale le stick sur les axes' },
  { id: 'square', label: 'Carrée', hint: 'Rectangle, direction préservée' },
  { id: 'custom', label: 'Personnalisée', hint: 'Forme libre mise à l’échelle' },
];
export const SIGNALS: { id: Signal; label: string }[] = [
  { id: 'rotation', label: 'Rotation' },
  { id: 'diagonals', label: 'Diagonales' },
  { id: 'ramp', label: 'Progression' },
  { id: 'release', label: 'Retour au centre' },
  { id: 'noise', label: 'Bruit' },
  { id: 'drift', label: 'Drift' },
  { id: 'extremes', label: 'Valeurs extrêmes' },
  { id: 'tour', label: 'Tous les signaux' },
];
/** Même ordre que `button::ALL` côté Rust. */
export const BUTTONS: { bit: number; label: string; name: string }[] = [
  { bit: 0x1000, label: 'A', name: 'A' },
  { bit: 0x2000, label: 'B', name: 'B' },
  { bit: 0x4000, label: 'X', name: 'X' },
  { bit: 0x8000, label: 'Y', name: 'Y' },
  { bit: 0x0100, label: 'LB', name: 'Bumper gauche (LB)' },
  { bit: 0x0200, label: 'RB', name: 'Bumper droit (RB)' },
  { bit: 0x0020, label: 'Vue', name: 'Vue (Back)' },
  { bit: 0x0010, label: 'Menu', name: 'Menu (Start)' },
  { bit: 0x0040, label: 'LS', name: 'Clic stick gauche (LS)' },
  { bit: 0x0080, label: 'RS', name: 'Clic stick droit (RS)' },
  { bit: 0x0001, label: 'Haut', name: 'Croix haut' },
  { bit: 0x0002, label: 'Bas', name: 'Croix bas' },
  { bit: 0x0004, label: 'Gauche', name: 'Croix gauche' },
  { bit: 0x0008, label: 'Droite', name: 'Croix droite' },
];
export const CALIB: { id: CalibStep; title: string; text: string; seconds: number }[] = [
  { id: 'rest', title: 'Repos', text: 'Posez la manette et ne touchez pas le stick.', seconds: 4 },
  { id: 'rotation', title: 'Rotations', text: 'Faites trois tours complets, lentement, en gardant le stick en butée.', seconds: 8 },
  { id: 'cardinals', title: 'Directions cardinales', text: 'Poussez à fond : droite, haut, gauche, bas.', seconds: 7 },
  { id: 'diagonals', title: 'Diagonales', text: 'Poussez à fond dans les quatre diagonales.', seconds: 7 },
  { id: 'release', title: 'Relâchement', text: 'Poussez à fond, relâchez d’un coup, puis ne touchez plus le stick.', seconds: 5 },
];
