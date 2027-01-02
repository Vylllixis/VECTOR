# Profils

Un profil contient tous les réglages des deux sticks, des gâchettes et des boutons. Il reste sur votre PC.

<img src="images/profils.png" width="760" alt="Liste des profils fournis et personnels.">

## Profils fournis

**Native** ne transforme rien et ne peut pas être modifié. Les autres sont des points de départ. Aucun gain en jeu n'a été
mesuré : essayez, comparez, gardez ce qui vous convient.

## Comparer

- **Avant / après** : dans le Stick Lab, un bouton **Après** apparaît dès qu'un réglage change, sauf si un profil B est choisi. Cliquez :
  il devient **Avant** et fait réécouter la version enregistrée. Il n'agit pas en Analyse. Si la sortie est active, le jeu
  reçoit la version choisie. Quitter le Stick Lab rend la main à vos réglages.
- **Comparer** superpose la forme et la courbe de chaque stick qui diffère, puis liste les réglages qui diffèrent du profil actif.
  Les boutons du haut **reprennent** une seule partie de l'autre profil, par exemple le stick d'un ami sans ses boutons. Le centre de vos
  sticks est gardé, et rien n'est enregistré avant `Ctrl+S`.

  <img src="images/comparer.png" width="700" alt="Comparaison de deux profils : boutons pour reprendre une partie, contours, courbes et réglages différents.">

- **Essayer en B** ajoute au Stick Lab un bouton marqué **A** ou **B** pour passer d'un profil à l'autre en direct.
- **`Ctrl+Alt+F11`** échange ensuite les deux sans quitter le jeu : B devient actif, et l'actif devient B. Une courte vibration le confirme.
  Rien ne change si des réglages ne sont pas enregistrés.

## Dupliquer

**Dupliquer** crée un nouveau profil à partir d'un autre. Si c'est le profil actif et que vous l'avez modifié, vos réglages en cours vont
dans la copie, qui devient active. L'original garde sa version enregistrée.

## Revenir en arrière

**Historique** garde les vingt dernières versions enregistrées de chaque profil. **Différences** montre ce que
chacune changerait. Restaurer une version n'efface pas la plus récente.
Un profil fourni peut toujours revenir à son état d'origine.

Un réglage non enregistré n'est pas perdu si VECTOR ou Windows s'arrête brutalement : VECTOR le propose au lancement suivant.

## Partager

**Partager** donne un code à copier dans une conversation, sur Discord par exemple. Votre ami le colle dans **Importer un profil**, page Profils :
il peut coller le message entier, VECTOR y trouve le code. Un code incomplet ou invalide est refusé, et un profil existant n'est jamais remplacé.

<img src="images/partager.png" width="760" alt="Fenêtre de partage : le code du profil et le bouton Copier le code.">

**Créer un fichier**, au même endroit, range le profil en `.vector.json` dans `%LOCALAPPDATA%\VECTOR\exports` : le lien **Ouvrir le dossier des exports**
vous y mène. Utile comme sauvegarde, ou si le code est trop long pour un message. Il s'importe avec **Choisir un fichier…**.

Lire un code demande VECTOR 0.11.0 ou plus récent ; le fichier marche avec les versions précédentes.

- Seule la version **enregistrée** est partagée. VECTOR le dit si des réglages sont encore en cours.
- **Nom et note** permet d'expliquer un réglage : la note part avec le profil.
- Un profil calibré contient le centre corrigé de la manette de son auteur. À l'import, VECTOR propose de le remettre à zéro.
  Ses zones mortes sont gardées : vérifiez-les, ou faites votre propre **Calibration**.

## Tout sauvegarder

En haut de la page Profils, **Tout sauvegarder** range tous vos profils enregistrés et les programmes associés dans un seul fichier,
`sauvegarde.json`, du dossier des exports. Copiez-le ailleurs que sur ce PC, sur une clé USB par exemple. Une nouvelle sauvegarde ne remplace pas la précédente.

Pour la reprendre, ici ou sur un autre PC : **Importer un profil**, puis **Choisir un fichier…**. VECTOR ajoute ce qui manque, sans rien
remplacer. Un profil fourni que vous aviez modifié arrive à côté de l'original, par exemple « Custom (2) ». Un programme déjà
associé ici garde son profil. Le profil actif ne change pas, sauf si **Suivre les programmes lancés** est actif et qu'un des jeux repris tourne déjà.

L'historique, les paramètres et le suivi des calibrations n'y sont pas. Si la manette change aussi, refaites la **Calibration**.
Ce fichier demande VECTOR 0.14.0 ou plus récent.

## Changer de profil avec des réglages en cours

VECTOR demande quoi en faire : **Rester ici**, **Enregistrer et passer**, ou **Abandonner et passer**. Depuis Native, qui est verrouillé,
vos réglages vont d'abord dans un nouveau profil. Si l'enregistrement échoue, vous restez sur le profil en cours.

## Changer de profil selon le jeu

En bas de la page, activez **Suivre les programmes lancés**, puis associez un nom d'exécutable, par exemple `jeu.exe`, à un profil. Il s'active au lancement du programme,
sauf si des réglages ne sont pas enregistrés : VECTOR le signale et garde le profil en cours.
Ouvrez d'abord le jeu : son nom est alors proposé dans le champ. Un jeu du Microsoft Store n'y apparaît
pas toujours : tapez alors son nom, lu dans l'onglet Détails du Gestionnaire des tâches. VECTOR regarde les noms des programmes et lesquels
ont une fenêtre, sans ouvrir aucun programme ni lire un titre. La sortie ne s'active jamais toute seule.
Pour associer un autre profil au même jeu, choisissez-le dans la liste à côté de son nom. Si le jeu tourne déjà, le changement agit aussitôt.

## Un profil a disparu ?

VECTOR n'efface jamais un fichier de profil qu'il ne comprend pas. Dans `%LOCALAPPDATA%\VECTOR\profils` :

- **Abîmé** : l'original reçoit le suffixe `.illisible`, et la dernière version saine de l'historique le remplace s'il y en a une.
- **Copié à la main** dans ce dossier : il rejoint la liste au lancement suivant, sous un nom libre.
- **Modifié par un autre programme pendant que VECTOR est ouvert** : cette version est gardée avec le suffixe `.ecarte` avant
  tout enregistrement.
- **Bloqué ou venu d'une version plus récente** : il reste tel quel, et reviendra au lancement où il sera lisible.

VECTOR l'annonce à chaque fois.

**Supprimé par vous** : sous la liste des profils, ouvrez **Profils supprimés** et cliquez **Restaurer**. Le profil revient avec son
historique, sans devenir actif. Un profil actif modifié ne se supprime pas : enregistrez ou annulez d'abord. Un programme qui lui était associé est à remettre.
