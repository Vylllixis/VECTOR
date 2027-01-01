# Journal des versions

Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/). Numérotation : [SemVer](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté
- Les réglages non enregistrés sont retrouvés après un plantage, une coupure ou un arrêt de Windows.
- Zoom de toute l'interface : `Ctrl` avec la molette, `+`, `-` ou `0`.
- Stick Lab : les flèches déplacent un point sur le graphique pour lire la sortie calculée. La traînée de sortie est plus épaisse que celle d'entrée.
- Premier lancement : une manette branchée pendant la simulation est signalée, une manette illisible n'est plus dite absente, et les boutons indisponibles expliquent pourquoi.
- Calibration : une étape ratée se refait aussitôt, et une direction oubliée est signalée. Les résultats simulés sont signalés comme tels.
- Les erreurs s'affichent dans les dialogues, et la calibration annonce ses étapes aux lecteurs d'écran.

### Corrigé
- Un réglage modifié pendant un enregistrement n'est plus perdu.
- Après une veille, une manette éteinte n'est plus affichée comme connectée.
- Un profil venu d'une version plus récente est laissé intact au lieu d'être mis à l'écart.
- Calibration : changer de mode l'arrête au lieu de fausser le résultat ; un relâchement raté ne fait plus tout reprendre.
- La fenêtre est réduite à la taille de l'écran au premier lancement.
- Une mesure coupée par un débranchement, une veille ou un changement de mode est annoncée comme interrompue.
- Une valeur tapée est prise en compte par `Ctrl+S`. Un choix refusé par le disque n'est plus affiché comme actif.
- Stick Lab : la légende et l'état du stick ne recouvrent plus le graphique.

## [0.3.0] - 2027-01-01

Première version avec installateur.

### Ajouté
- Installateur Windows : un seul fichier à ouvrir, sans droits administrateur, avec raccourcis et désinstallation.
- Liens vers l'aide, la page officielle du pilote et les dossiers de VECTOR. Un message explique un démarrage impossible.

### Modifié
- Profils et réglages vont toujours dans `%LOCALAPPDATA%\VECTOR`. Un ancien dossier `data`, placé à côté de l'exécutable, est
  copié au premier lancement ; l'original n'est pas touché.
- Sortie vers les jeux : l'emplacement de la manette virtuelle est cherché plus longtemps et vérifié. Le diagnostic exporté
  détaille l'essai. Vérifié en simulation, pas encore sur le PC où le problème a été vu.
- La manette 3D porte des marquages propres à VECTOR, sans logo de fabricant.

### Corrigé
- Des réglages ou un profil bloqués un instant par un autre programme ne sont plus remplacés par les valeurs par défaut.
- Stick Lab : bords nets autour des zones. Comparaison de profils entièrement en français.
- Relancer VECTOR pouvait afficher un dossier nommé « VECTOR » au lieu de l'application.

## [0.2.0] - 2026-12-29

### Ajouté
- Aimant d'angle : cale le stick sur 4 ou 8 directions sans ajouter de zone morte.
- Carte de réponse du Stick Lab, calculée par le vrai moteur.
- Manette en 3D, animée en direct, désactivée par défaut.

## [0.1.0] - 2026-12-29

### Ajouté
- Lecture de la manette, Stick Lab, courbes, zones mortes, gâchettes, boutons, calibration guidée.
- Profils avec historique, comparaison, import et export.
- Sortie optionnelle vers les jeux par ViGEmBus, avec arrêt d'urgence `Ctrl+Alt+F12`.
- `vector-verify`, outil de contrôle indépendant.

[Non publié]: https://github.com/Vylllixis/VECTOR/compare/v0.3.0...develop
[0.3.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.3.0
