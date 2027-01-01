# Essais manuels

Grille à remplir pour ce que les tests automatiques ne couvrent pas : une main sur la manette, ou un pilote. Les emplacements de `vector-verify` commencent à 0, ceux de VECTOR à 1.

## Environnement

| | |
|---|---|
| Date | |
| PC, processeur, version de Windows | |
| Connexion (USB ou dongle), cadence choisie dans Synapse | |
| Synapse ouvert ? Steam ouvert ? | |
| ViGEmBus, HidHide (versions) | |

## A. Lecture, sans pilote

| N° | Étape | Attendu | Observé | OK ? |
|---|---|---|---|---|
| A1 | Brancher la manette en mode PC, ouvrir VECTOR | « Connectée », mode Analyse | | |
| A2 | Bouger sticks, gâchettes, boutons sur Accueil | Le dessin suit, chaque bouton au bon endroit | | |
| A3 | `vector-verify lire --slot 0` en parallèle | Mêmes valeurs que VECTOR | | |
| A4 | Appuyer sur M1 à M6 | Rien, sauf affectation à un bouton standard dans Synapse | | |
| A5 | Accueil, **Tester la vibration** | Vibration brève, puis arrêt | | |
| A6 | Débrancher, puis rebrancher sur un autre port | Message, puis reprise automatique | | |
| A7 | Mettre en veille, réveiller | Lecture reprise | | |
| A7 bis | Sortie active : mettre en veille, réveiller, puis `vector-verify liste` | Une seule manette, message « Sortie arrêtée après une veille » | | |
| A7 ter | Sortie active : changer d'utilisateur, attendre 5 s, revenir | Même chose, avec « cette session Windows n'était plus à l'écran » | | |
| A8 | Diagnostic, tourner le stick 10 s | Noter cadence des paquets, médiane et P99 | | |
| A9 | `vector-verify cadence --slot 0`, stick en rotation | Ordre de grandeur proche de A8 | | |

## B. Réglage du stick gauche

| N° | Étape | Attendu | Observé | OK ? |
|---|---|---|---|---|
| B1 | Prévisualisation, profil Native | Entrée et sortie confondues, écart 0,000 | | |
| B2 | Rocket League Square, stick à 45° en butée | Sortie proche de (1 ; 1) | | |
| B3 | Rocket League Hybrid 50, même geste | Sortie proche de (0,85 ; 0,85) | | |
| B4 | Calibration complète | Centre et zone morte plausibles, annulation possible | | |
| B5 | Diagnostic, mesurer au repos puis en rotation | Noter bruit P99 et circularité | | |
| B6 | Aimant d'angle 8°, stick presque à droite | Sortie Y exactement 0, centre toujours sensible | | |
| B7 | Zone morte axiale 10 %, stick le long de chaque axe | Croix visible jusqu'aux bords, autre axe à 0 | | |
| B8 | Accueil en 3D, bouger et presser chaque commande | Bonne pièce, bon sens, sans retard visible | | |
| B9 | Comparer la 3D à la manette, face, tranche et dos | Noter les écarts de forme | | |
| B10 | Calibrer le stick gauche deux fois de suite, une seule manette branchée | Deux lignes dans **Suivi de ce stick**, écart inférieur à 0,5 point | | |
| B11 | Gâchettes, butées mécaniques courtes, **Régler sur ma gâchette** | 100 % atteint en butée | | |
| B12 | Boutons, **Recompter depuis zéro**, vingt appuis sur A | Vingt appuis comptés, aucun réappui signalé | | |
| B13 | Jeu en mode fenêtré, **Vue compacte** | Visible devant le jeu ; stick, gâchettes et boutons en direct | | |
| B14 | Vue compacte sur un second écran, le débrancher, **Fenêtre complète** | Fenêtre complète visible sur l'écran restant | | |
| B15 | Manette sans fil, charge lue par Windows | Niveau plausible en haut de la fenêtre | | |

## C. Sortie effective, après `sortie.md`

| N° | Étape | Attendu | Observé | OK ? |
|---|---|---|---|---|
| C1 | `vector-verify liste` avant activation | Une manette | | |
| C2 | Activer la sortie avec Rocket League Square, « Cacher la vraie manette » décoché | « Sortie active » | | |
| C3 | `vector-verify liste` | Un emplacement de plus | | |
| C4 | Tenir le stick à 45°, `attendu --slot 1 --lx 1 --ly 1 --tol 0.05` | Conforme, code 0 | | |
| C5 | `comparer --entree 0 --sortie 1 --duree 20` | Écart visible en diagonale, faible sur les axes | | |
| C6 | `double --duree 10` sans masquage | Double entrée signalée, code 2 | | |
| C7 | Réactiver la sortie, « Cacher la vraie manette » coché, puis `liste` ; arrêter, puis `liste` | Une seule manette, virtuelle, puis la vraie seule. **Sinon, arrêter ici.** | | |
| C8 | Maintenir A et `Ctrl+Alt+F12` | A relâché, manette virtuelle retirée | | |
| C9 | Débrancher la manette, sortie active, stick poussé | Sortie au neutre | | |
| C10 | Terminer VECTOR par le Gestionnaire des tâches | Manette virtuelle retirée, avertissement à la relance | | |
| C11 | Restauration de `sortie.md`, puis `liste` | Identique à C1 | | |

## D. Rocket League, hors ligne seulement

| N° | Étape | Attendu | Observé | OK ? |
|---|---|---|---|---|
| D1 | Vérifier les règles à jour d'Epic et de Psyonix | Position écrite trouvée ou non | | |
| D2 | Lancer depuis Epic sans anti-triche, Steam fermé, entraînement libre | Le jeu démarre | | |
| D3 | Sortie active, conduire | Une seule entrée, pas de second joueur | | |
| D4 | Arrêt d'urgence en jeu | Voiture au neutre | | |
| D5 | Sortie active, provoquer une vibration du jeu (choc, boost) | La vraie manette vibre, puis s'arrête | | |
| D6 | Arrêter la sortie pendant une vibration | Elle cesse aussitôt | | |

Un essai réussi ici ne prouve pas que la sortie est autorisée en ligne.

## E. Performances sur le PC principal

| Mesure | Valeur | Conditions |
|---|---|---|
| Processeur, fenêtre visible / réduite | | |
| Mémoire au départ / après 2 h | | |
| Intervalle de boucle, médiane et P99 | | |

## Anomalies

| N° | Description | Reproductible ? | Gravité |
|---|---|---|---|
| | | | |
