# Dépannage

| Problème | À essayer |
|---|---|
| La manette n'est pas détectée | Câble qui transmet les données, pas seulement la charge. Mode PC, voyant vert : le mode HID (violet) n'est pas lu. |
| M1 à M6 ne réagissent pas | Normal, Windows ne les distingue pas. Associez-les à un bouton standard dans Synapse. |
| Mes réglages n'ont aucun effet en jeu | Normal sans la sortie. Voir [Sortie vers les jeux](sortie.md). |
| Le jeu reçoit deux manettes | La vraie et la virtuelle sont visibles. Voir [le masquage](sortie.md#3-masquer-la-manette-aux-jeux). |
| La sortie s'est arrêtée seule | Normal après une veille, un changement d'utilisateur ou un bureau à distance fermé. **Sortie coupée : pourquoi ?**, en haut à droite, donne la raison. Réactivez-la si besoin. |
| Steam change la manette | Désactivez Steam Input pour ce jeu. VECTOR n'a pas besoin de Steam. |
| La cadence de paquets semble faible | Windows ne compte que les changements : tournez le stick en continu. |
| VECTOR ne s'ouvre pas | Un message indique la cause. Vérifiez que « Microsoft Edge WebView2 Runtime » est dans les applications installées. |
| « Emplacement de la manette virtuelle introuvable » | Problème connu sur certains PC. Réessayez une fois, puis exportez un diagnostic et [signalez-le](https://github.com/Vylllixis/VECTOR/issues/new/choose). |

## Envoyer un diagnostic

Page **Diagnostic**, bouton **Exporter**. Le fichier `diagnostic.json` est créé dans `%LOCALAPPDATA%\VECTOR\exports`. Il contient
l'état du système et des mesures, sans nom d'utilisateur ni numéro de série. Rien n'est envoyé : c'est vous qui le joignez.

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
Si la vraie manette reste invisible, c'est HidHide qui la masque : décochez « Enable device hiding », puis rebranchez-la.
