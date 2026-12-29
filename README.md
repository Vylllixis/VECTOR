# VECTOR

Studio de réponse pour manettes sous Windows 11 : lecture, réglage des sticks et des gâchettes,
comparaison en direct, et sortie optionnelle vers les jeux par une manette virtuelle.
Tout reste sur le PC : ni compte, ni réseau, ni télémétrie.

## Démarrage rapide

1. Ouvrir `portable\VECTOR.exe`. L'exécutable n'est pas signé : SmartScreen peut afficher un avertissement.
2. Brancher la Wolverine en USB, en mode PC (XInput, voyant vert). La barre du haut affiche « Connectée ».
3. Choisir **Prévisualisation**, puis ouvrir **Stick Lab**. Le cercle bleu est l'entrée, le losange violet
   la sortie calculée. Changer la forme, une zone morte ou une courbe agit aussitôt.
   Le fond montre l'effet réel du réglage : zone morte, directions calées, zone libre. Survoler un point affiche sa sortie.
4. Enregistrer (`Ctrl+S`). `Native` est verrouillé : VECTOR propose un nouveau nom.

Sans manette, le mode **Simulation** fournit des signaux de test.

**Important.** Une prévisualisation n'a aucun effet sur les jeux. Pour que Rocket League reçoive la
réponse modifiée, il faut un pilote de manette virtuelle, que VECTOR n'installe jamais. Lire
[docs/SORTIE.md](docs/SORTIE.md) avant de décider.

## Prérequis

| Pour | Il faut |
|---|---|
| Utiliser VECTOR | Windows 11 x64 et WebView2, déjà présent dans Windows 11 |
| La sortie vers les jeux | ViGEmBus 1.22.0, et HidHide pour éviter la double entrée |
| Compiler | Rust 1.101.0, Node.js 26, un éditeur de liens (ci-dessous) et une connexion pour les dépendances |

## Les quatre modes

| Mode | Effet |
|---|---|
| Analyse | Lecture seule, sans transformation. Mode de démarrage. |
| Prévisualisation | Calcule la sortie et l'affiche. Rien n'est transmis. |
| Simulation | Signaux déterministes, sans manette. Jamais transmis. |
| Sortie active | Transmet à la manette virtuelle. Bouton « Sortie inactive », en haut à droite. |

**Arrêt d'urgence : `Ctrl+Alt+F12`**, y compris en jeu. La sortie passe au neutre et la manette virtuelle est retirée.

Autres raccourcis : `Ctrl+S` enregistrer, `Ctrl+Z` annuler, `Ctrl+Y` rétablir.

## Garder le stick bien droit

| Réglage | Effet | Quand |
|---|---|---|
| **Aimant d'angle** | À moins de l'angle choisi, le stick se cale exactement sur 4 ou 8 directions | Garder la précision près du centre |
| **Zone morte axiale** | Croix de largeur fixe jusqu'aux bords, avec zone morte au centre | Couper aussi les petits mouvements |

## Manette en 3D

Désactivée par défaut. Accueil, bouton **3D**, ou Stick Lab, **Manette 3D**. Glisser pour tourner, molette pour zoomer, cliquer une pièce
pour la régler. M1 à M6 sont dessinés mais ne bougent pas : Windows ne les distingue pas. Modèle refait d'après photos, pas un scan.

## Vérifier avec un outil indépendant

`vector-verify.exe` lit Windows comme le ferait un jeu et ne partage aucun code avec VECTOR.

```
portable\vector-verify.exe liste
portable\vector-verify.exe lire --slot 0
portable\vector-verify.exe comparer --entree 0 --sortie 1 --duree 20
portable\vector-verify.exe double
```

Procédure complète : [TEST_REPORT.md](TEST_REPORT.md) et [tools/vector-verify/README.md](tools/vector-verify/README.md).

## Compiler

Deux chaînes possibles :

- **MSVC**, la plus courante : Rust par rustup et les « Build Tools for Visual Studio » (charge C++). Non essayée ici.
- **GNU**, celle utilisée pour cette version : Rust `x86_64-pc-windows-gnu` et w64devkit 2.12.1 dans le `PATH`.
  w64devkit range `libgcc_eh` dans `libgcc` : créer une archive vide avec
  `ar rcs <dossier>\libgcc_eh.a`, puis `set LIBRARY_PATH=<dossier>`.

Avec les scripts :

```powershell
.\scripts\compiler.ps1     # contrôles, tests, puis version portable dans dist\VECTOR
.\scripts\lancer.ps1       # ajouter -Portable pour garder les données à côté de l'exécutable
.\scripts\diagnostic.ps1   # état du système, lecture seule
.\scripts\assembler-zip.ps1
```

Windows bloque par défaut les scripts PowerShell. VECTOR ne change pas ce réglage. Les mêmes étapes à la main,
depuis la racine :

```
cd ui
npm ci
npm run check
npm test
npm run build
cd ..
cargo test --workspace --locked
cargo build --release --locked -p vector
cd tools\vector-verify
cargo test --locked
cargo build --release --locked
```

Les exécutables sont dans `target\release\` et `tools\vector-verify\target\release\`. Avec la chaîne GNU,
`WebView2Loader.dll` doit rester à côté de `vector.exe`.

Test de bout en bout, fenêtre visible, VECTOR fermé au préalable : `node ui\e2e\run.mjs target\release\vector.exe`.

## Données

Profils, historique, réglages et journal se trouvent dans `%LOCALAPPDATA%\VECTOR`. Si un dossier `data` existe
à côté de `VECTOR.exe`, il est utilisé à la place. Le journal est désactivable dans **Paramètres**.

## Dépannage

| Symptôme | À faire |
|---|---|
| Manette non détectée | Câble de données, mode PC (voyant vert). Le mode HID (voyant violet) n'est pas lu. |
| M1 à M6 invisibles | Normal : XInput ne les connaît pas. Les associer à un bouton standard dans Synapse. |
| La fenêtre ne s'ouvre pas | Vérifier WebView2 avec `diagnostic.ps1`, et qu'aucun autre VECTOR n'est ouvert. |
| Cadence de paquets faible | XInput ne compte que les changements d'état : tourner le stick en continu. |
| Le jeu reçoit deux manettes | `vector-verify double`, puis le masquage ciblé de `docs/SORTIE.md`. |
| Profil disparu | VECTOR met de côté les fichiers illisibles, sans les supprimer, et l'annonce au démarrage. |
| Steam modifie la manette | Désactiver Steam Input. VECTOR n'a pas besoin de Steam. |

## Revenir au fonctionnement d'origine

Tant que la sortie n'a pas été activée, il n'y a rien à restaurer : la manette n'est jamais modifiée.
Après usage de la sortie : `Ctrl+Alt+F12` ou fermer VECTOR. Si HidHide masque la manette, suivre la
restauration de [docs/SORTIE.md](docs/SORTIE.md).

## Désinstaller

1. Désactiver le masquage HidHide s'il a été configuré.
2. Supprimer le dossier de VECTOR, puis `%LOCALAPPDATA%\VECTOR` (profils compris).
3. Facultatif : retirer ViGEmBus et HidHide dans « Applications installées », si aucun autre logiciel ne les utilise.

VECTOR n'écrit pas dans le registre, n'installe ni service ni tâche et ne démarre pas avec Windows.
