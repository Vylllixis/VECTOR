# Prise en main

## 1. Brancher

Branchez la manette en USB. Une Wolverine doit être en mode PC, voyant **vert**. La barre du haut affiche « Connectée ».

Sans manette, choisissez **Simulation** en haut : un signal de test bouge à sa place.

## 2. Choisir un mode

| Mode | Ce qui se passe |
|---|---|
| Analyse | VECTOR lit la manette sans rien transformer. C'est le mode de démarrage. |
| Prévisualisation | VECTOR calcule la sortie et l'affiche. Les jeux ne voient aucun changement. |
| Simulation | Un signal de test remplace la manette. Il n'est jamais transmis. |
| Sortie active | La sortie calculée va aux jeux. Bouton en haut à droite, voir [Sortie vers les jeux](sortie.md). |

## 3. Régler le stick

Passez en **Prévisualisation** et ouvrez **Stick Lab**. Le cercle bleu est votre geste, le losange violet la sortie.

<img src="images/stick-lab.png" width="760" alt="Stick Lab : zone morte en orange au centre, directions calées en vert.">

**Je veux…**, en haut des réglages, ouvre directement le bon endroit :

| Vous voulez | Utilisez |
|---|---|
| Supprimer un tremblement au repos | La page **Calibration**, qui propose une valeur. À la main : **Zones mortes**, intérieure |
| Plus de finesse près du centre | **Courbes**, type progressive ou points libres |
| Des diagonales qui vont plus loin | **Forme de sortie**, cercle-carré ou carré |
| Aller parfaitement droit en visant presque droit | **Aimant d'angle** : près d'un axe, le stick se cale dessus |
| Ignorer les petits écarts sur l'autre axe, même stick poussé à fond | **Zones mortes**, mode axial, puis intérieure |

Vous jouez sans la sortie de VECTOR ? **Calibration** donne aussi une zone morte à essayer dans les réglages du jeu. C'est un point
de départ calculé sur votre manette, pas une valeur vérifiée dans chaque jeu.

Le fond du graphique montre l'effet réel du réglage : il est calculé par le même moteur que la sortie.

## 4. Enregistrer

`Ctrl+S`. Le profil **Native** est verrouillé et sert de référence : VECTOR vous propose un nouveau nom.

## Raccourcis

| Touches | Action |
|---|---|
| `Ctrl+Alt+F12` | Arrêt d'urgence de la sortie, même en jeu |
| `Ctrl+S` | Enregistrer le profil |
| `Ctrl+Z`, `Ctrl+Y` | Annuler, rétablir |
| `Ctrl+1` à `Ctrl+9` | Changer de page |
| `Échap` | Fermer le dernier message, ou le panneau de réglages en fenêtre étroite |
| Flèches, sur le graphique du Stick Lab | Lire la sortie calculée en un point |
| `Ctrl+molette`, `Ctrl++`, `Ctrl+-`, `Ctrl+0` | Agrandir, réduire, taille normale |

## Manette en 3D

Sur l'accueil, bouton **3D**. Glissez pour tourner, molette pour zoomer, cliquez une pièce pour ouvrir ses réglages.
Le modèle est refait d'après photos. Elle est désactivée au départ, car elle sollicite davantage la carte graphique.
