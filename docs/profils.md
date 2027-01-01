# Profils

Un profil contient tous les réglages des deux sticks, des gâchettes et des boutons. Il reste sur votre PC.

<img src="images/profils.png" width="760" alt="Liste des profils fournis et personnels.">

## Profils fournis

**Native** ne transforme rien et ne peut pas être modifié. Les autres sont des points de départ. Aucun gain en jeu n'a été
mesuré : essayez, comparez, gardez ce qui vous convient.

## Comparer

- **Comparer** affiche les réglages qui diffèrent du profil actif.
- **Choisir en B** ajoute un bouton dans le Stick Lab pour passer d'un profil à l'autre en direct.

## Revenir en arrière

**Historique** garde les vingt dernières versions enregistrées de chaque profil. Restaurer une version n'efface pas la plus récente.
Un profil fourni peut toujours revenir à son état d'origine.

Un réglage non enregistré n'est pas perdu si VECTOR ou Windows s'arrête brutalement : VECTOR le propose au lancement suivant.

## Partager

**Exporter** crée un fichier `.vector.json` dans `%LOCALAPPDATA%\VECTOR\exports`. Votre ami utilise le bouton d'import de la
page Profils. Un fichier invalide est refusé, et un profil existant n'est jamais remplacé.

## Changer de profil selon le jeu

En bas de la page, activez **Suivre les programmes lancés**, puis associez un nom d'exécutable, par exemple `jeu.exe`, à un profil. Il s'active au lancement du programme.
VECTOR lit seulement la liste des noms, sans ouvrir aucun programme. La sortie ne s'active jamais toute seule.

## Un profil a disparu ?

Un fichier illisible est mis de côté dans `%LOCALAPPDATA%\VECTOR\profils`, avec le suffixe `.illisible`, et VECTOR l'annonce au
démarrage. Un profil supprimé reste récupérable dans le dossier `historique`.
