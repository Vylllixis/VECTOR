# Journal des versions

Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/). Numérotation : [SemVer](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté
- **Avant / après** dans le Stick Lab : dès qu'un réglage change, un bouton fait réécouter la version enregistrée, et son contour
  reste visible en pointillés. Un profil B choisi garde la priorité.
- Calibration et Diagnostic disent en phrases ce que fait le stick : où il s'arrête, de combien il rebondit, où il va le moins
  loin. La calibration donne aussi une zone morte à essayer dans le jeu, pour jouer sans la sortie de VECTOR.
- Historique d'un profil : « Différences » montre ce qu'une version changerait avant de la restaurer.

### Modifié
- La manette 3D ne se recharge plus à chaque changement de page. Sa mémoire est rendue après une minute, ou dès qu'elle est
  désactivée.

### Corrigé
- Comparaison de profils : les boutons changés et les points de courbe sont écrits en clair, au lieu de « 14 valeurs ».

### Modifié
- Utilisation au clavier seul : forme libre réglable point par point, contenu qui défile dès l'arrivée sur une page, `Échap`
  pour fermer le dernier message ou le panneau de réglages en fenêtre étroite.

### Corrigé
- `Alt+F4` puis `Entrée` quittait sans enregistrer : le choix sans perte est maintenant proposé en premier.
- Une flèche sur la liste des profils activait chaque profil traversé : elle ouvre la liste.
- Deux paramètres changés coup sur coup : l'un des deux pouvait être perdu.
- Profil activé au lancement d'un jeu : l'écran pouvait garder l'ancien, et un réglage touché au même instant être perdu.
- Un double clic ne crée plus deux profils et ne supprime plus deux règles ; une valeur tapée sans être validée est signalée à
  la fermeture.
- Écoute du profil B juste après un réglage : le moteur pouvait rester sur le profil A. Son contour suit aussi le bon stick.
- Un VECTOR lancé en administrateur est reconnu : un second ne s'ouvre plus à côté (non essayé).
- Profil ou paramètres modifiés par un autre programme pendant que VECTOR est ouvert : cette version est mise de côté au lieu
  d'être écrasée.
- Profil abîmé : sa version précédente est reprise de l'historique. Profil actif bloqué au démarrage : il reste votre choix.
- Une valeur invalide dans les paramètres ne remet plus tous les autres à zéro.
- Un profil copié à la main dans le dossier des profils rejoint la liste, et un export ne remplace plus le précédent.
- `Ctrl+Z` annule aussi un réglage depuis son champ, et les flèches partent de la valeur tapée.
- `F5` ne recharge plus l'interface, ce qui effaçait l'annulation et les mesures. Une flèche n'efface plus les résultats d'une
  calibration.

## [0.6.0] - 2027-01-01

VECTOR plus léger et plus régulier derrière un jeu, et plus clair quand une manette se débranche. Vérifié en simulation
et sur machine virtuelle, pas encore avec une vraie manette.

### Modifié
- Lecture de la manette plus régulière quand un jeu occupe tout le processeur : VECTOR passe avant, et refuse l'économie
  d'énergie que Windows 11 applique aux programmes cachés.
- Affichage plus léger derrière un jeu : manette 3D ralentie, aucun dessin quand rien ne bouge, Historique allégé sans
  perdre de pic.
- Les composants Windows dont VECTOR dépend au démarrage ne sont chargés que depuis le dossier du système.

### Corrigé
- Fermer la fenêtre de la sortie pendant l'activation l'annule vraiment.
- Calibration : la correction ne remplace plus les réglages d'un profil choisi entre-temps, et un changement
  d'emplacement de la manette abandonne les captures.
- Un brouillon enregistré ne déclenche plus le changement de profil d'un jeu déjà lancé.
- Manette absente : VECTOR dit si une autre est branchée ou si la recherche est limitée à un emplacement, avec le bouton
  qui débloque. La raison d'une coupure de la sortie reste affichée, et les messages attendent le retour dans VECTOR.

## [0.5.0] - 2027-01-01

Entrée plus fiable, interface plus lisible. Les corrections d'entrée sont vérifiées en simulation, pas encore sur une
vraie manette.

### Modifié
- Dialogues : bouton Fermer partout, refus affichés dedans, et le focus du clavier revient au bouton d'origine. Les messages
  restent plus longtemps, trente secondes pour une erreur, et attendent tant qu'ils sont survolés.
- Le contraste élevé de Windows, le lecteur d'écran et les forts zooms sont mieux pris en compte. Lecteur d'écran non
  essayé réellement.
- Historique du Stick Lab : entrée en tirets, sortie en trait épais. La zone plafonnée a un contour visible.

### Corrigé
- Une lecture manquée de la manette coupait l'entrée pendant une seconde : elle reprend en quelques millisecondes.
- Filtre de bruit : stick relâché dans la zone morte, la sortie revient toujours à zéro.
- Gâchette en mode numérique : elle se relâche même avec un seuil très bas, et son état est oublié après un débranchement.
- Anti-zone morte par axe : stick à fond dans une direction, l'autre axe ne saute plus au moindre bruit (sauf
  rampe réglée à 0).
- Un fichier de profil invalide ne peut plus remplir l'écran avec son message d'erreur.

## [0.4.0] - 2027-01-01

Réglages mieux protégés, premier lancement mieux expliqué.

### Ajouté
- Les réglages non enregistrés sont retrouvés après un plantage ou un arrêt brutal.
- Zoom de toute l'interface : `Ctrl` avec la molette, `+`, `-` ou `0`. Le graphique du Stick Lab se lit aussi aux flèches.
- Une manette branchée pendant la simulation est signalée, une manette illisible n'est plus dite absente, et un bouton
  indisponible explique pourquoi.

### Modifié
- Calibration : une étape ratée se refait aussitôt, une direction oubliée est signalée, et un résultat simulé est annoncé
  comme tel.
- L'affichage passe à 30 images par seconde quand un autre programme, comme un jeu, est au premier plan. La lecture de la
  manette ne change pas.

### Corrigé
- Un réglage modifié pendant un enregistrement n'est plus perdu. Un profil bloqué au démarrage, ou venu d'une
  version plus récente, n'est jamais remplacé.
- Après une veille, une manette éteinte n'est plus affichée comme connectée. Une mesure coupée est annoncée comme interrompue.
- La fenêtre tient dans l'écran au premier lancement, et la légende du Stick Lab ne recouvre plus le graphique.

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

[Non publié]: https://github.com/Vylllixis/VECTOR/compare/v0.5.0...develop
[0.5.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.5.0
[0.4.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.4.0
[0.3.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.3.0
