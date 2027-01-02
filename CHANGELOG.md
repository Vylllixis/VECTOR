# Journal des versions

Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/). Numérotation : [SemVer](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté
- Calibration : **Corriger aussi d'autres profils…** reporte le centre mesuré sur les profils choisis, sans toucher à leurs autres réglages.

## [0.25.0] - 2027-01-02

Moins d'étapes pour changer de profil, annuler un réglage et retrouver la zone morte du jeu.
Vérifié sur machine virtuelle, avec des données d'essai et sans vraie manette.

### Ajouté
- **Annuler** et **Rétablir** en haut de la fenêtre, sur toutes les pages, dès qu'un réglage a changé.
- Calibration : la zone morte à essayer dans le jeu se retrouve en rouvrant la page, avec la date de la mesure.
- Profils : le profil associé à un jeu se change directement dans la liste, sans supprimer la règle.

### Modifié
- Changer de profil avec des réglages en cours n'est plus refusé : VECTOR propose de rester, d'enregistrer ou d'abandonner.

### Corrigé
- Un réglage touché pendant un changement de profil lent n'est plus perdu.
- Annuler juste après un enregistrement revient à la version enregistrée, pas à une plus ancienne.

## [0.24.0] - 2027-01-02

Une mise à jour qui s'annule tout de suite, et une calibration plus sûre.
Vérifié sur machine virtuelle. L'abandon de la calibration au débranchement n'est pas encore vérifié sur une vraie manette.

### Modifié
- Calibration : débrancher la manette entre deux étapes abandonne les captures, pour ne jamais mélanger deux manettes.
- Gâchettes et Boutons disent quand les valeurs viennent du signal de test.

### Corrigé
- Mise à jour : **Annuler** répond tout de suite, même si le réseau est figé. Il fallait parfois attendre plus de vingt secondes.
- Mise à jour : une version retirée ou remplacée depuis le lancement de VECTOR n'est plus proposée en boucle.
- Calibration d'un stick très décalé : la zone morte proposée garde bien ses 25 % de marge une fois le centre corrigé.

## [0.23.0] - 2027-01-02

La sortie vers les jeux résiste mieux à un refus passager du pilote.
Vérifié avec de faux pilotes, pas encore avec ViGEmBus, HidHide et une vraie manette.

### Corrigé
- Sortie : un seul état non pris par le pilote pouvait couper la sortie en pleine partie, ou faire échouer l'activation. VECTOR le renvoie aussitôt, et ne coupe que si le refus dure une demi-seconde.
- HidHide : à l'arrêt, le masquage reste actif si un autre logiciel a caché un appareil pendant la sortie.
- HidHide : une manette restée cachée après un arrêt difficile est rendue, même si la sortie repart sans la cacher.

## [0.22.0] - 2027-01-02

Vos réglages en cours ne se perdent plus en copiant ou en supprimant un profil.
Vérifié sur machine virtuelle, en simulation.

### Modifié
- **Dupliquer** le profil actif modifié garde vos réglages en cours : ils vont dans la copie, qui devient active.
- Supprimer un profil : la fenêtre dit si Native va le remplacer, et quels programmes ne l'activeront plus.

### Corrigé
- Supprimer le profil actif effaçait ses réglages non enregistrés sans prévenir. VECTOR demande maintenant de les enregistrer ou de les annuler.
- Juste après cette suppression, choisir un autre profil pouvait être refusé à tort.
- Enregistrer sous un nouveau nom ne peut plus laisser un profil à moitié créé si l'écriture échoue.
- Le dossier des exports est recréé s'il a été effacé pendant que VECTOR est ouvert.
- Lancer un jeu dont le profil est déjà actif ne vide plus `Ctrl+Z`.

## [0.21.0] - 2027-01-02

Des écrans plus clairs, et un affichage faux corrigé dans le Stick Lab.
Vérifié sur machine virtuelle, en simulation.

### Modifié
- Accueil : un lien ouvre directement la fenêtre de la sortie, avec ses conditions.
- Le premier enregistrement rappelle que la sortie est inactive, donc que les jeux ne reçoivent pas vos réglages.
- Calibration : le bouton **Appliquer la correction** suit les résultats, et rappelle qu'il reste à enregistrer.
- Textes plus simples : sortie, forme, courbes, boutons. « Norme » devient « Distance ».

### Corrigé
- Stick Lab : une « direction calée » s'affichait parfois au bord de la zone morte alors que l'aimant était désactivé.
- Profils, avec un fort zoom : le titre et les boutons ne s'écrasent plus.

## [0.20.0] - 2027-01-02

Un profil supprimé par erreur se retrouve en un clic.
Vérifié sur machine virtuelle.

### Ajouté
- Page Profils, **Profils supprimés** : un profil supprimé se remet dans la liste en un clic, avec son historique.
- Vue compacte : un bouton ramène à la fenêtre de la sortie, et passe en orange si la sortie s'est coupée. Rien ne s'active sans votre accord.

## [0.19.0] - 2027-01-02

Le contrôle de la sortie ajouté en 0.18.0 pouvait rater une panne : mise à jour conseillée si vous utilisez la sortie.
Vérifié en simulation et sur machine virtuelle, pas encore avec ViGEmBus et une vraie manette.

### Ajouté
- Un jeu associé à un profil est lancé : VECTOR rappelle que la sortie est inactive, donc que le jeu ne reçoit pas vos réglages.
- Diagnostic : le dernier résultat du contrôle de la manette virtuelle y figure.

### Corrigé
- Sortie vers les jeux : le contrôle pouvait ne rien dire d'une manette virtuelle muette si le stick n'était tenu qu'une demi-seconde, et effaçait son alerte au relâchement.
- Vue compacte : sa place est gardée aussi quand on ferme VECTOR depuis elle.
- Calibration : changer de stick aussitôt après une mesure pouvait la ranger sous l'autre stick dans le suivi.
- Batterie faible : le message annonçait à tort que la sortie s'arrêterait.

## [0.18.0] - 2027-01-02

Savoir tout de suite si la sortie fonctionne, et voir ses boutons pendant une partie.
Vérifié en simulation et sur machine virtuelle, pas encore avec ViGEmBus ni devant un vrai jeu.

### Ajouté
- Sortie vers les jeux : après l'activation, sa fenêtre reste ouverte, vérifie que la manette virtuelle montre bien ce que VECTOR envoie, et dit quoi faire sinon.
- Vue compacte : les boutons tenus s'affichent sous les gâchettes.

## [0.17.0] - 2027-01-01

Les vibrations du jeu sont renvoyées à votre manette quand la sortie est active.
Vérifié avec un faux pilote, pas encore avec ViGEmBus et une vraie manette.

### Ajouté
- Sortie vers les jeux : les vibrations demandées par le jeu sont renvoyées à la vraie manette. Une case permet de couper les vibrations.

## [0.16.0] - 2027-01-01

La vue compacte montre aussi les gâchettes, et reste là où vous la mettez.
Vérifié en simulation et sur machine virtuelle, pas encore devant un vrai jeu ni avec deux écrans.

### Ajouté
- Vue compacte : les deux gâchettes s'affichent sous le stick.
- Vue compacte : elle revient à l'endroit et à la taille que vous lui aviez donnés.

## [0.15.0] - 2027-01-01

Voir son stick bouger pendant une partie, sans cacher le jeu.
Vérifié en simulation et sur machine virtuelle, pas encore devant un vrai jeu ni avec deux écrans.

### Ajouté
- Stick Lab, **Vue compacte** : une petite fenêtre avec le graphique du stick, qui reste visible devant un jeu en mode fenêtré.

## [0.14.0] - 2027-01-01

Voir si un stick se décale avec le temps, et garder tous ses profils en lieu sûr.
Vérifié en simulation et sur machine virtuelle. Le suivi n'a pas encore été essayé avec une vraie manette.

### Ajouté
- Page Calibration, **Suivi de ce stick** : chaque calibration d'une vraie manette est gardée sur ce PC, pour voir si l'écart du centre augmente avec le temps. Effaçable à tout moment.
- Page Profils, **Tout sauvegarder** : tous vos profils et programmes associés dans un seul fichier, à reprendre avec **Importer un profil**. Rien n'est remplacé.

## [0.13.0] - 2027-01-01

Prendre le meilleur d'un autre profil sans tout changer, et envoyer un diagnostic en un clic.
Vérifié en simulation et sur machine virtuelle.

### Ajouté
- Page Diagnostic, **Copier** : le diagnostic se colle directement dans un message, sans chercher le fichier.
- Comparer deux profils permet de reprendre une seule partie de l'autre : un stick, les gâchettes ou les boutons. Le centre de vos sticks est gardé.

## [0.12.0] - 2027-01-01

Retrouver toute la course d'une gâchette, même avec des butées, et choisir un jeu sans taper son nom.
Vérifié en simulation et sur machine virtuelle, pas encore avec une vraie manette.

### Ajouté
- Page Gâchettes, **Régler sur ma gâchette** : mesure la course réelle et règle les zones mortes, pour atteindre 100 % même avec des butées.
- Activation automatique : les programmes ouverts sont proposés dans le champ. Certains jeux du Microsoft Store restent à taper.

### Corrigé
- Page Boutons : plus rien ne dépasse à droite avec un zoom de 200 %.

## [0.11.0] - 2027-01-01

Partager un profil par un simple code, repérer un bouton usé, et voir la charge de sa manette.
Vérifié en simulation et sur machine virtuelle, pas encore avec une vraie manette.

### Ajouté
- Partager un profil par un code à coller dans une conversation : page Profils, **Partager**. **Importer un profil** accepte ce code, même au milieu d'un message,
  ou un fichier.
- Page Boutons : les appuis sont comptés, et un bouton qui se réappuie moins de 30 ms après un relâchement est signalé. Utile pour repérer un contact usé.
- Charge d'une manette sans fil affichée en haut, avec un message quand elle devient faible. Hors sortie active, et seulement si la manette la communique à Windows ; non vérifié sur matériel réel.

### Corrigé
- Plusieurs `Ctrl+Alt+F11` de suite ne laissent plus qu'un message, celui du profil actif.

## [0.10.0] - 2027-01-01

Des thèmes, les nouveautés lisibles dans VECTOR, et un raccourci pour comparer deux profils en jeu.
Vérifié en simulation et sur machine virtuelle, pas encore avec une vraie manette.

### Ajouté
- Thèmes : VECTOR, Noir, Graphite, Nuit violette, Clair, Sable, ou selon Windows. Les graphiques et la barre de titre suivent.
- Couleur d'accent au choix, en plus des six proposées. Elle est ajustée à l'écran si elle se lit mal sur le thème.
- Les nouveautés se lisent dans VECTOR : avant d'installer une mise à jour, dans le menu juste après, et à tout moment dans Paramètres, même sans connexion.
- `Ctrl+Alt+F11` échange le profil actif et le profil B sans quitter le jeu, avec une courte vibration pour confirmer.

### Corrigé
- Accueil : les noms LB et RB ne disparaissent plus quand on appuie dessus.

## [0.9.0] - 2027-01-01

Mettre VECTOR à jour sans quitter l'application, et une seule manette visible dans les jeux. Vérifié en simulation et sur machine virtuelle, pas encore avec une
vraie manette.

### Ajouté
- **Mettre à jour** apparaît dans le menu quand une nouvelle version existe. VECTOR la télécharge, vérifie son empreinte, l'installe et se relance.
  La recherche au démarrage interroge GitHub et se coupe dans Paramètres. Cette version-ci s'installe encore à la main.
- Écran partagé dans Rocket League : avec HidHide installé, VECTOR cache la vraie manette aux jeux pendant la sortie et la rend à l'arrêt.
  Essayé avec un faux pilote seulement, pas encore avec HidHide.
- Le diagnostic exporté garde la cause d'une panne : dernière coupure de la sortie, dernière erreur interne, versions de Windows et de WebView2.
  Il ne contient aucun nom d'utilisateur, de profil ou de programme.
- Une erreur interne est signalée au lancement suivant, une fenêtre vide explique quoi faire, et un guide de dépannage couvre les messages importants.

### Corrigé
- Calibration et Diagnostic : une large zone où le stick va moins loin compte dans la correction au lieu d'être signalée à moitié.
- Les messages ne couvrent plus la page : quatre au plus, et les erreurs restent en priorité.
- Exporter fonctionne même quand le moteur est arrêté. Si le pilote provoque une erreur interne, la manette virtuelle est retirée.
- Deux messages d'erreur montraient le nom d'utilisateur Windows dans un chemin.

## [0.8.2] - 2027-01-01

Une calibration qui ne propose plus de correction fausse. Vérifié en simulation et sur machine virtuelle, pas encore avec une
vraie manette.

### Corrigé
- Calibration : un stick lâché trop tard, jamais poussé ou effleuré au repos faussait la zone morte proposée. Ces captures sont
  maintenant refusées ou signalées, avec la raison. Un tour mal appuyé ne passe plus pour une butée usée.
- Diagnostic : plus de cadence de manette affichée en simulation, relâchements rapprochés tous comptés, et tracé interrompu quand
  la manette est débranchée.
- Réglage refusé : la raison s'affiche sur toutes les pages, et `Ctrl+S` explique pourquoi rien n'est enregistré.
- Gâchettes : les curseurs ne mènent plus à un réglage refusé, et ceux que le mode numérique ignore sont grisés.
- Zones mortes différentes en horizontal et en vertical : les deux restent visibles, et un curseur n'en écrase plus une.
- Copier un stick vers l'autre garde le centre de chacun. Un nom de profil déjà pris reçoit un numéro.
- Le contour de sortie dessiné suit la courbe et l'anti-zone morte par axe. Un geste sans effet n'efface plus « Rétablir ».

## [0.8.1] - 2027-01-01

Une mise à jour plus sûre, et la sortie mieux arrêtée. Vérifié en simulation et sur machine virtuelle, pas encore avec une vraie
manette.

### Corrigé
- Mise à jour : l'installateur remplace directement l'ancienne version. Il conseillait de désinstaller d'abord, ce qui menait à une case
  effaçant les profils.
- La sortie s'arrête aussi quand on change d'utilisateur Windows ou que l'on ferme un bureau à distance. À la fermeture de VECTOR,
  elle est coupée avant tout le reste.
- Relancer VECTOR pendant qu'il se ferme fonctionne après une courte attente, au lieu de ne rien faire.
- Heure du PC qui recule : l'historique d'un profil ne perd plus la version qu'il vient de garder.
- Aimant d'angle : les curseurs et « Réinitialiser » ne mènent plus à un réglage que VECTOR refuse d'enregistrer.
- Manette 3D interrompue par la carte graphique : elle reste choisie, au lieu d'être désactivée pour de bon.
- Messages plus justes : activation trop lente de la sortie, et calibration qui change le type de votre zone morte.
- Guides relus bouton par bouton, avec un petit lexique.

## [0.8.0] - 2027-01-01

Comprendre ce qu'un réglage change, et ce que fait vraiment votre stick. Vérifié en simulation et sur machine virtuelle, pas
encore avec une vraie manette.

### Ajouté
- **Avant / après** dans le Stick Lab : dès qu'un réglage change, un bouton fait réécouter la version enregistrée, et son contour
  reste visible en pointillés. Un profil B choisi garde la priorité.
- Calibration et Diagnostic disent en phrases ce que fait le stick : où il s'arrête, de combien il rebondit, où il va le moins
  loin. La calibration donne aussi une zone morte à essayer dans le jeu, pour jouer sans la sortie de VECTOR.
- « Je veux… » en haut du Stick Lab : cinq buts courants, chacun ouvre le réglage qui convient sans rien changer.
- **Comparer** et **Différences** superposent le contour et la courbe de chaque stick qui diffère.
- Partage de profils : note modifiable, lien vers le dossier des exports, et avertissement si l'export laisse de côté des
  réglages en cours. À l'import, le centre corrigé d'une autre manette peut être remis à zéro, et un nom déjà pris devient
  « Nom (2) ».
- Historique d'un profil : « Différences » montre ce qu'une version changerait avant de la restaurer.

### Modifié
- La manette 3D ne se recharge plus à chaque changement de page. Sa mémoire est rendue après une minute, ou dès qu'elle est
  désactivée.

### Corrigé
- Comparaison de profils : les boutons changés et les points de courbe sont écrits en clair, au lieu de « 14 valeurs ».

## [0.7.0] - 2027-01-01

Moins de surprises : rien ne se perd par une touche de trop, un double clic ou un fichier modifié ailleurs. Vérifié en
simulation et sur machine virtuelle, pas encore avec une vraie manette.

### Modifié
- Utilisation au clavier seul : forme libre réglable point par point, contenu qui défile dès l'arrivée sur une page, `Échap`
  pour fermer le dernier message ou le panneau de réglages en fenêtre étroite.
- Un profil copié à la main dans le dossier des profils rejoint la liste, et un export ne remplace plus le précédent.

### Corrigé
- `Alt+F4` puis `Entrée` quittait sans enregistrer : le choix sans perte est proposé en premier. Une valeur tapée sans être
  validée est aussi signalée.
- Une flèche sur la liste des profils les activait un par un : elle ouvre la liste. `F5` ne recharge plus l'interface.
- Profil activé au lancement d'un jeu, ou écoute du profil B : dans de rares cas, l'écran et le moteur ne suivaient pas le
  même profil.
- Deux paramètres changés coup sur coup : l'un pouvait être perdu. Un double clic pouvait créer deux profils ou supprimer deux
  règles.
- Profil ou paramètres modifiés par un autre programme pendant que VECTOR est ouvert : cette version est mise de côté au lieu
  d'être écrasée.
- Profil abîmé : sa dernière version saine est reprise de l'historique. Une valeur invalide dans les paramètres ne remet plus
  les autres à zéro.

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

[Non publié]: https://github.com/Vylllixis/VECTOR/compare/v0.25.0...develop
[0.25.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.25.0
[0.24.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.24.0
[0.23.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.23.0
[0.22.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.22.0
[0.21.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.21.0
[0.20.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.20.0
[0.19.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.19.0
[0.18.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.18.0
[0.17.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.17.0
[0.16.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.16.0
[0.15.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.15.0
[0.14.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.14.0
[0.13.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.13.0
[0.12.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.12.0
[0.11.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.11.0
[0.10.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.10.0
[0.9.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.9.0
[0.8.2]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.8.2
[0.8.1]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.8.1
[0.8.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.8.0
[0.7.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.7.0
[0.6.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.6.0
[0.5.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.5.0
[0.4.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.4.0
[0.3.0]: https://github.com/Vylllixis/VECTOR/releases/tag/v0.3.0
