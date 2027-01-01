# Journal des versions

Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/). Numérotation : [SemVer](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté
- Installateur Windows : un seul fichier à ouvrir, sans droits administrateur, avec raccourcis et désinstallation.
- Liens vers l'aide, la page officielle du pilote et les dossiers de VECTOR, ouverts par Windows à votre demande.
- Si VECTOR ne peut pas démarrer, un message explique pourquoi au lieu de ne rien afficher.

### Modifié
- Profils, historique et réglages vont toujours dans `%LOCALAPPDATA%\VECTOR`. Un ancien dossier `data`, placé à côté
  de l'exécutable, est copié au premier lancement ; l'original n'est pas touché.
- La manette 3D porte des marquages propres à VECTOR, sans logo de fabricant.

### Corrigé
- La comparaison de profils affichait des identifiants internes en anglais.
- Relancer VECTOR pouvait afficher un dossier de l'Explorateur nommé « VECTOR » au lieu de l'application.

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

[Non publié]: https://github.com/Vylllixis/VECTOR/commits/develop
