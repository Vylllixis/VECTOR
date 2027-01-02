# Prise en main

## 1. Brancher

Branchez la manette en USB. Une Wolverine doit être en mode PC, voyant **vert**. La barre du haut affiche « Connectée ».

Sans manette, choisissez **Simulation** en haut : un signal de test bouge à sa place.

Si elle est sans fil et que Windows connaît sa charge, le niveau s'affiche au même endroit, avec un message quand il devient faible.
Pendant la sortie, VECTOR ne le lit plus et ne l'affiche pas, pour ne rien ajouter entre la manette et le jeu : regardez-le avant.
Certaines manettes ne le communiquent pas : rien ne s'affiche alors. Lecture non vérifiée sur matériel réel.

## 2. Choisir un mode

| Mode | Ce qui se passe |
|---|---|
| Analyse | VECTOR lit la manette sans rien transformer. C'est le mode de démarrage. |
| Prévisualisation | VECTOR calcule la sortie et l'affiche. Les jeux ne voient aucun changement. |
| Simulation | Un signal de test remplace la manette. Il n'est jamais transmis. |
| Sortie active | La sortie calculée va aux jeux. Bouton en haut à droite, voir [Sortie vers les jeux](sortie.md). |

## 3. Régler le stick

Passez en **Prévisualisation** et ouvrez **Stick Lab**. Sans manette, restez en **Simulation** : vos réglages y sont aussi appliqués. Le cercle bleu est votre geste, le losange violet la sortie.

<img src="images/stick-lab.png" width="760" alt="Stick Lab : zone morte en orange au centre, directions calées en vert.">

**Je veux…**, en haut des réglages, se déplie et mène au bon endroit. En fenêtre étroite, affichez d'abord les réglages avec le dernier
bouton en haut à droite du Stick Lab.

| Vous voulez | Utilisez |
|---|---|
| Supprimer un tremblement au repos | La page **Calibration**, qui propose une valeur. À la main : **Zones mortes**, intérieure |
| Plus de finesse près du centre | **Courbes**, type progressive ou points libres |
| Des diagonales qui vont plus loin | **Forme de sortie**, cercle-carré ou carré |
| Aller parfaitement droit en visant presque droit | **Aimant d'angle** : près d'un axe, le stick se cale dessus |
| Ignorer les petits écarts sur l'autre axe, même stick poussé à fond | **Zones mortes**, mode axial, puis intérieure |

Après une **calibration**, cliquez **Appliquer la correction**, essayez, puis enregistrez. Si une zone morte est proposée, elle est radiale et
remplace votre mode actuel.

La correction du centre est enregistrée par profil. **Corriger aussi d'autres profils…** la reporte sur ceux que vous choisissez, sans
toucher à leurs autres réglages. Ne choisissez que les profils qui servent avec cette manette.

Vous jouez sans la sortie de VECTOR ? **Calibration** donne aussi une zone morte à essayer dans les réglages du jeu. C'est un point
de départ calculé sur votre manette, pas une valeur vérifiée dans chaque jeu. Vous la retrouvez en rouvrant la page, avec la date de la mesure.

Chaque calibration d'une vraie manette est gardée sur votre PC. **Suivi de ce stick**, sur la même page, montre si l'écart du centre
augmente avec le temps. Gardez les mêmes réglages dans Synapse pour que la comparaison ait un sens. **Effacer le suivi** supprime tout.

<img src="images/suivi.png" width="760" alt="Page Calibration : suivi d'un stick, avec deux mesures d'exemple et l'écart entre elles.">

Pour voir votre stick bouger pendant un essai en jeu, mettez le jeu en **mode fenêtré**, puis cliquez l'épingle **Vue compacte** du Stick Lab.
VECTOR devient une petite fenêtre, en haut à droite de l'écran et devant les autres, avec le graphique du stick, les deux gâchettes et les boutons tenus. Déplacez-la ou
redimensionnez-la comme toute fenêtre : elle reviendra au même endroit après un retour à la fenêtre complète. Le bouton en haut à droite ramène la fenêtre complète ; la prise, à côté, ouvre en plus la fenêtre de la sortie. D'ici là, les
raccourcis d'enregistrement, d'annulation et de page sont sans effet. Rien n'est ajouté dans le jeu, et un jeu en
plein écran exclusif la cachera.

<img src="images/compacte.png" width="300" alt="Vue compacte : le graphique du stick gauche, les deux gâchettes, les boutons tenus, le mode et le profil.">

Le fond du graphique montre l'effet réel du réglage : il est calculé par le même moteur que la sortie.

## 4. Régler les gâchettes

Page **Gâchettes**, choisissez LT ou RT. Chacune a sa course, sa courbe et son mode numérique, qui répond tout ou rien.

Votre manette a des butées qui raccourcissent la gâchette, ou une gâchette usée ? **Régler sur ma gâchette** la mesure au repos, puis
enfoncée à fond et tenue une seconde, et règle les deux zones mortes : la sortie utilise alors toute sa plage sur la course qui reste.
Refaites la mesure après avoir changé une butée. `Ctrl+Z` revient en arrière.

## 5. Enregistrer

`Ctrl+S`. Le profil **Native** est verrouillé et sert de référence : VECTOR vous propose un nouveau nom.

## Les mots de VECTOR

| Mot | Sens |
|---|---|
| Brouillon | Vos réglages en cours, pas encore enregistrés. Ils agissent déjà sur ce que VECTOR affiche. |
| Zone morte | Petit mouvement ignoré autour du centre. Radiale : un rond. Axiale : chaque axe est traité seul. |
| Drift | Stick lâché qui n'indique pas exactement le centre |
| Distance | Éloignement du centre : 0 au repos, environ 1 en butée |
| P99 | 99 % des mesures sont sous cette valeur |
| Dispersion du rayon | De combien la butée varie selon la direction. 0 % : un cercle parfait. Mesurée depuis le point d'arrêt du stick : un centre décalé l'augmente un peu |
| XInput | La façon dont Windows présente une manette Xbox aux jeux |
| Synapse | Le logiciel de Razer pour la Wolverine |

## Raccourcis

| Touches | Action |
|---|---|
| `Ctrl+Alt+F12` | Arrêt d'urgence de la sortie, même en jeu |
| `Ctrl+Alt+F11` | Échanger le profil actif et le profil B, même en jeu |
| `Ctrl+S` | Enregistrer le profil |
| `Ctrl+Z`, `Ctrl+Y` | Annuler, rétablir |
| `Ctrl+1` à `Ctrl+9` | Changer de page |
| `Échap` | Fermer le dernier message, ou le panneau de réglages depuis celui-ci, en fenêtre étroite |
| Flèches, sur le graphique du Stick Lab | Lire la sortie calculée en un point |
| `Ctrl+molette`, `Ctrl++`, `Ctrl+-`, `Ctrl+0` | Agrandir, réduire, taille normale |

## Manette en 3D

Sur l'accueil, bouton **3D**. Glissez pour tourner, molette pour zoomer, cliquez une pièce pour ouvrir ses réglages.
Le modèle est refait d'après photos. Elle est désactivée au départ, car elle sollicite davantage la carte graphique.
