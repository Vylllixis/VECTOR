# Sortie vers les jeux

> **Expérimental.** Sans cette étape, VECTOR lit, calcule et affiche, mais aucun jeu ne reçoit vos réglages. La sortie est testée
> avec une fausse manette virtuelle, **pas encore validée avec le vrai pilote**. Sur au moins un PC, elle refuse de démarrer :
> voir [le problème connu](#problème-connu).

## À savoir avant

- **Ne l'utilisez pas en ligne.** Aucune position officielle d'Epic ou de Psyonix, éditeurs de Rocket League, sur les manettes virtuelles n'a été trouvée.
  Limitez-vous à `vector-verify` et à l'entraînement hors ligne, sans anti-triche.
- **Il faut un pilote, ViGEmBus**, que VECTOR n'installe jamais. Il est signé et répandu, mais archivé depuis novembre 2023 : une
  faille future ne serait pas corrigée. Il s'installe avec les droits administrateur.
- **Un jeu voit deux manettes**, la vraie et la virtuelle, sauf si [HidHide cache la vraie](#3-cacher-la-vraie-manette-aux-jeux).
- **Les vibrations du jeu sont renvoyées à la vraie manette.** Une case les coupe, dans la fenêtre de la sortie. Vérifié avec un faux
  pilote seulement. Si la manette vibre encore après un arrêt forcé de VECTOR, débranchez-la un instant.
- **La sortie s'arrête seule** après une veille, un changement d'utilisateur ou la fermeture d'un bureau à distance. Elle ne repart
  jamais d'elle-même. Un simple verrouillage (`Win+L`) ne l'arrête pas : arrêtez-la avant de laisser votre PC.
- Ne désactivez jamais l'intégrité de la mémoire, Secure Boot ou une autre protection pour un pilote.

Sans pilote, les réglages de Synapse et du jeu restent la voie la plus simple.

## 1. Installer ViGEmBus

1. Créer un point de restauration Windows.
2. Télécharger la version 1.22.0 depuis <https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0>, et nulle part
   ailleurs. Le domaine `vigem.org` n'appartient plus à l'auteur.
3. Clic droit, Propriétés, Signatures numériques : le signataire doit être Nefarius Software Solutions.
4. Installer, redémarrer si demandé.
5. Dans VECTOR, **Diagnostic** doit indiquer ViGEmBus « Actif ».

## 2. Premier essai, sans jeu

Le plus simple : après l'activation, la fenêtre reste ouverte. Tenez un stick : VECTOR dit si Windows montre bien,
sur la manette virtuelle, ce qu'il envoie. Pour la rouvrir : **Diagnostic**, **Gérer la sortie**. Cela ne prouve pas que le jeu la lit.

Pour un contrôle complet, `vector-verify` est un petit outil installé avec VECTOR : il lit les manettes comme le ferait un jeu. Ouvrez **Terminal** et placez-vous
dans son dossier :

```powershell
cd $env:LOCALAPPDATA\Programs\VECTOR
```

1. `.\vector-verify liste` : noter le numéro de la manette. L'outil compte à partir de 0, VECTOR à partir de 1.
2. Dans VECTOR : **Prévisualisation**, profil `Rocket League Square`, puis bouton **Sortie inactive** en haut à droite. Cochez « J'ai compris ces
   limites… », puis **Activer la sortie**. Après une coupure, ce bouton s'appelle **Sortie coupée : pourquoi ?** et donne la raison.
   Avec HidHide, décochez **Cacher la vraie manette** pour cet essai : `vector-verify` ne la verrait plus.
3. `.\vector-verify liste` : un second emplacement est apparu.
4. `.\vector-verify comparer --entree 0 --sortie 1 --duree 20`, en tenant plusieurs directions. Remplacez 0 et 1 par les numéros
   relevés aux étapes 1 et 3.
5. Bouton **Arrêter la sortie** ou `Ctrl+Alt+F12`, puis `.\vector-verify liste` : l'état initial est revenu. VECTOR repasse en Analyse.

## 3. Cacher la vraie manette aux jeux

Windows ne permet pas à VECTOR de modifier ce que la vraie manette envoie : il crée donc une seconde manette, virtuelle. Un jeu voit les deux,
et Rocket League peut passer en **écran partagé**. HidHide, un pilote du même auteur que ViGEmBus, cache la vraie.

1. Télécharger HidHide depuis <https://github.com/nefarius/HidHide/releases/latest>, vérifier le signataire comme pour ViGEmBus,
   l'installer, puis **redémarrer Windows**.
2. Brancher une seule manette. Fermer le jeu et « HidHide Configuration Client ».
3. Dans VECTOR, bouton **Sortie inactive** : laisser **Cacher la vraie manette aux jeux pendant la sortie** coché, puis activer.
4. Lancer le jeu **ensuite** : un jeu déjà ouvert peut garder la vraie manette.

VECTOR règle HidHide lui-même, sans droits administrateur, et retire à l'arrêt seulement ce qu'il a ajouté. Si un autre logiciel a caché un appareil entre-temps, le masquage reste actif pour lui. Avant de créer la manette virtuelle, il contrôle
avec `vector-verify` qu'un programme ordinaire ne voit plus la vraie. Si elle reste visible, la sortie ne démarre pas et VECTOR dit quoi faire.
Si ce contrôle n'a pas répondu, la sortie démarre avec un avertissement.

Si vous aviez déjà d'autres appareils dans la liste de HidHide, avec le masquage désactivé, ils sont cachés aussi pendant la sortie.

Pendant la sortie, ne changez pas la manette de port USB et ne passez pas du câble au sans-fil : Windows la prendrait pour une autre, et elle redeviendrait visible. Synapse peut aussi la perdre
pendant ce temps : ajoutez-le à l'onglet *Applications* de HidHide s'il doit rester actif.

**Vérifié avec un faux pilote seulement**, pas encore avec HidHide et une vraie manette. Cacher la manette ne change rien à l'avertissement sur le jeu en ligne.

## 4. Restaurer

| Situation | Action |
|---|---|
| Arrêt normal | **Arrêter la sortie**, `Ctrl+Alt+F12`, ou fermer VECTOR |
| VECTOR a planté | Windows ferme la connexion au pilote, qui retire la manette virtuelle. Contrôler avec `.\vector-verify liste`. |
| Une manette virtuelle reste visible | Redémarrer Windows |
| VECTOR a été fermé de force, ou le PC éteint pendant la sortie, et la vraie manette est invisible | Relancer VECTOR : il la rend au démarrage |
| La vraie manette est toujours invisible partout | Décocher « Enable device hiding » dans HidHide, puis rebrancher la manette |
| Tout retirer | Décocher le masquage, puis désinstaller HidHide et ViGEmBus dans « Applications installées », et redémarrer |

Après un arrêt anormal en sortie active, VECTOR redémarre en lecture seule et le signale.

## Problème connu

« Emplacement de la manette virtuelle introuvable. La sortie reste inactive pour éviter une boucle. Exportez un diagnostic pour le signaler. »

Windows attribue un emplacement à chaque manette. Si VECTOR ne sait pas lequel est le sien, il pourrait relire sa propre sortie
comme si c'était votre geste : il préfère ne pas démarrer. Le cas a été vu sur un PC avec ViGEmBus 1.22.0 et sans HidHide.

Depuis la 0.3.0, VECTOR cherche plus longtemps et de plusieurs façons. C'est vérifié en simulation, **pas encore sur le PC concerné**. Si le message
revient, réessayez une fois, puis **Diagnostic**, **Exporter**, et joignez `diagnostic.json` à un
[signalement](https://github.com/Vylllixis/VECTOR/issues/new/choose).
