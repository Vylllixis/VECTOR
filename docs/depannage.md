# Dépannage

| Problème | À essayer |
|---|---|
| « Aucune manette détectée » | Câble qui transmet les données, pas seulement la charge. Mode PC, voyant vert : le mode HID (violet) n'est pas lu. Avec HidHide, ajoutez `VECTOR.exe` dans son onglet « Applications ». |
| « Manette illisible » | La manette est branchée dans un autre mode que Xbox (XInput). Changez son mode, puis rebranchez-la. |
| « Aucune manette sur l'emplacement… » | Cliquez **Chercher partout** : VECTOR ne surveillait qu'un seul emplacement. |
| Un bouton s'appuie deux fois tout seul | Page **Boutons**, **Recompter depuis zéro**, puis vingt appuis un à un : la colonne **Appuis** doit dire vingt. Un réappui moins de 30 ms après un relâchement est signalé. VECTOR ne voit pas un rebond plus court que l'envoi de la manette. |
| M1 à M6 ne réagissent pas | Normal, Windows ne les distingue pas. Associez-les à un bouton standard dans Synapse. |
| Mes réglages n'ont aucun effet en jeu | Normal sans la sortie. Voir [Sortie vers les jeux](sortie.md). |
| La sortie s'est arrêtée seule | Normal après une veille, un changement d'utilisateur ou un bureau à distance fermé. **Sortie coupée : pourquoi ?**, en haut à droite, donne la raison. Réactivez-la si besoin. |
| Steam change la manette | Désactivez Steam Input pour ce jeu. VECTOR n'a pas besoin de Steam. |
| La cadence de paquets semble faible | Windows ne compte que les changements : tournez le stick en continu. |
| « Pilote ViGEmBus absent » | [Installez-le vous-même](sortie.md) : VECTOR ne le fait jamais. |
| « Pilote ViGEmBus installé mais arrêté » ou « Accès au pilote ViGEmBus refusé par Windows » | Redémarrez Windows, puis réinstallez le pilote si rien ne change. |
| « La version installée de ViGEmBus n'est pas compatible » | Installez la [1.22.0](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). |
| « Activation trop longue » ou « La manette virtuelle n'a pas pu être créée ou mise à jour » | Réessayez une fois. Si cela se répète, redémarrez Windows, puis exportez un diagnostic. |
| « Raccourci d'urgence indisponible » | Un autre logiciel utilise `Ctrl+Alt+F12`. Le bouton **Arrêter** fonctionne toujours. |
| « Le moteur ne répond pas » ou « Moteur arrêté » | Exportez un diagnostic, puis redémarrez VECTOR. |
| Le jeu passe en écran partagé, ou voit deux manettes | [Cacher la vraie manette](sortie.md#3-cacher-la-vraie-manette-aux-jeux) avec HidHide, puis lancer le jeu après avoir activé la sortie. |
| La mise à jour affiche une erreur | Vérifiez votre connexion ou réessayez plus tard. Vous pouvez toujours [installer à la main](installation.md#mettre-à-jour). Un fichier à l'empreinte incorrecte n'est jamais gardé. |
| VECTOR s'est fermé pour la mise à jour et n'est pas revenu | Relancez-le depuis le menu Démarrer. Si la version n'a pas changé, installez la nouvelle à la main. |
| Un profil a disparu | Il est sans doute conservé à côté. Voir [les profils](profils.md). |
| VECTOR ne s'ouvre pas | Voir [ci-dessous](#vector-ne-souvre-pas). |
| « Emplacement de la manette virtuelle introuvable » | Problème connu sur certains PC. Réessayez une fois, puis exportez un diagnostic et [signalez-le](https://github.com/Vylllixis/VECTOR/issues/new/choose). |

## VECTOR ne s'ouvre pas

1. Un message s'affiche : suivez-le. `Ctrl+C` en copie le texte, utile pour un signalement.
2. « Microsoft Edge WebView2 Runtime » manque dans « Applications installées » : relancez l'installateur de VECTOR en étant connecté à Internet.
3. La fenêtre reste vide : redémarrez Windows, puis relancez VECTOR.
4. Rien n'y fait : [signalez-le](https://github.com/Vylllixis/VECTOR/issues/new/choose). La version de VECTOR se lit dans « Applications installées ».
   Si `%LOCALAPPDATA%\VECTOR` contient `dernier-arret.json` ou `arret-precedent.json`, joignez-les : ils ne notent que la version,
   l'heure, la partie de VECTOR touchée et l'endroit de l'erreur dans le code.

## Envoyer un diagnostic

Page **Diagnostic**, **avant** de redémarrer VECTOR : la raison d'une coupure ne survit pas à un redémarrage. **Copier** met le texte dans le
presse-papiers, à coller dans un message. **Exporter** en fait un fichier, à joindre.

Le fichier `diagnostic.json` est créé dans `%LOCALAPPDATA%\VECTOR\exports`. Il contient les versions de Windows, de WebView2 et de
VECTOR, l'état des pilotes, les modèles de manettes, la dernière activation de la sortie, sa dernière coupure, la dernière erreur
interne et des mesures. Aucun nom d'utilisateur, de profil ou de programme, aucun numéro de série. Rien n'est envoyé : c'est vous qui le joignez.

## Vérifier avec un autre outil

`vector-verify.exe`, installé avec VECTOR, lit la manette comme le ferait un jeu et ne partage aucun code avec lui.
Dans un terminal :

```powershell
cd $env:LOCALAPPDATA\Programs\VECTOR
.\vector-verify.exe liste
```

`.\vector-verify --aide` affiche toutes ses commandes. Pour un contrôle complet : [procédure détaillée](../tools/vector-verify/README.md).

## Revenir au fonctionnement d'origine

VECTOR ne modifie jamais la manette. Cliquez **Arrêter la sortie**, appuyez sur `Ctrl+Alt+F12` ou fermez VECTOR : la manette virtuelle disparaît.
Si la vraie manette reste invisible, relancez VECTOR, qui la rend au démarrage. Sinon, dans HidHide, décochez « Enable device hiding », puis rebranchez-la.
