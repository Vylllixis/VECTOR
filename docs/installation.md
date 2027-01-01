# Installation

Il faut Windows 11 en 64 bits. Windows 10 est accepté par l'installateur, mais n'a pas été essayé.

1. Téléchargez `VECTOR-Setup-x.y.z.exe` depuis [la dernière version](https://github.com/Vylllixis/VECTOR/releases/latest).
2. Ouvrez-le et suivez les étapes. Aucun droit administrateur n'est demandé.
3. Lancez VECTOR depuis le bureau ou le menu Démarrer.

## Avertissement de Windows

Windows peut afficher « Windows a protégé votre ordinateur ». Ce message apparaît pour tout programme **non signé** et peu
téléchargé : un certificat de signature est payant, et VECTOR n'en a pas.

Si le fichier vient bien de la page ci-dessus, choisissez **Informations complémentaires**, puis **Exécuter quand même**.
Ne désactivez jamais votre antivirus.

Pour vérifier le fichier, comparez son empreinte à celle affichée sur la page de la version :

```powershell
Get-FileHash .\VECTOR-Setup-x.y.z.exe
```

Une empreinte identique prouve que le téléchargement est intact. Elle ne remplace pas une signature : ne téléchargez VECTOR que
depuis cette page.

## Mettre à jour

Quand une nouvelle version existe, **Mettre à jour** apparaît en bas du menu de gauche. VECTOR la télécharge depuis la page officielle,
vérifie son empreinte, se ferme, l'installe et se relance. Rien ne s'installe sans votre clic, et la fenêtre montre d'abord les nouveautés. Il faut d'abord arrêter la sortie vers les
jeux et enregistrer vos réglages. Cette fonction existe à partir de la 0.9.0.

Après une mise à jour, **Nouveautés** apparaît au même endroit jusqu'à ce que vous l'ouvriez. Elles restent lisibles, sans connexion, dans
**Paramètres**, **Mises à jour**.

La recherche se fait à chaque démarrage : GitHub reçoit alors votre adresse IP et la version de VECTOR, comme pour une page visitée. Pour la couper :
**Paramètres**, **Mises à jour**, **Chercher au démarrage**. **Vérifier maintenant** reste disponible.

À la main : ouvrez le nouvel installateur. Il ferme VECTOR, qui demande d'abord quoi faire de réglages non enregistrés, et remplace l'ancienne version. Vos données sont conservées.
Si VECTOR vous pose une question, répondez-y d'abord : après dix secondes, l'installateur propose de forcer la fermeture.

Vers la 0.8.0 ou une version plus ancienne, l'installateur conseille « Désinstaller avant d'installer ». Choisissez **Ne pas désinstaller** :
c'est suffisant. Si vous désinstallez quand même, ne cochez pas la suppression des données.

## Où sont mes données ?

| Dossier | Contenu |
|---|---|
| `%LOCALAPPDATA%\Programs\VECTOR` | Le programme |
| `%LOCALAPPDATA%\VECTOR` | Profils, historique, exports, réglages, suivi des calibrations, place de la vue compacte, journal facultatif |

Avant la version 0.3.0, un dossier `data` pouvait se trouver à côté de l'exécutable. VECTOR le copie s'il en trouve un au
même endroit que lui. Sinon, fermez VECTOR et copiez vous-même son contenu dans `%LOCALAPPDATA%\VECTOR`.

## Désinstaller

Dans Windows : **Paramètres**, **Applications installées**, **VECTOR**, **Désinstaller**. Vos profils restent sur le PC,
sauf si vous cochez la suppression des données. Elle efface aussi l'historique et les exports : copiez ailleurs ceux à garder.

ViGEmBus et HidHide sont indépendants. Si vous les avez installés, retirez-les au même endroit, après avoir désactivé
le masquage de la manette dans HidHide.
