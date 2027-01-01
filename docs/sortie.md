# Sortie vers les jeux

> **Expérimental.** Sans cette étape, VECTOR lit, calcule et affiche, mais aucun jeu ne reçoit vos réglages. La sortie est testée
> avec une fausse manette virtuelle, **pas encore validée avec le vrai pilote**. Sur au moins un PC, elle refuse de démarrer :
> voir [le problème connu](#problème-connu).

## À savoir avant

- **Ne l'utilisez pas en ligne.** Aucune position officielle d'Epic ou de Psyonix, éditeurs de Rocket League, sur les manettes virtuelles n'a été trouvée.
  Limitez-vous à `vector-verify` et à l'entraînement hors ligne, sans anti-triche.
- **Il faut un pilote, ViGEmBus**, que VECTOR n'installe jamais. Il est signé et répandu, mais archivé depuis novembre 2023 : une
  faille future ne serait pas corrigée. Il s'installe avec les droits administrateur.
- **Un jeu peut voir deux manettes**, la vraie et la virtuelle. HidHide peut masquer la vraie, sans garantie avec une manette XInput.
- **Le jeu ne fait plus vibrer la manette** : VECTOR ne renvoie pas les vibrations.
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

`vector-verify` est un petit outil installé avec VECTOR : il lit les manettes comme le ferait un jeu. Ouvrez **Terminal** et placez-vous
dans son dossier :

```powershell
cd $env:LOCALAPPDATA\Programs\VECTOR
```

1. `.\vector-verify liste` : noter le numéro de la manette. L'outil compte à partir de 0, VECTOR à partir de 1.
2. Dans VECTOR : **Prévisualisation**, profil `Rocket League Square`, puis bouton **Sortie inactive** en haut à droite. Cochez « J'ai compris ces
   limites… », puis **Activer la sortie**. Après une coupure, ce bouton s'appelle **Sortie coupée : pourquoi ?** et donne la raison.
3. `.\vector-verify liste` : un second emplacement est apparu.
4. `.\vector-verify comparer --entree 0 --sortie 1 --duree 20`, en tenant plusieurs directions. Remplacez 0 et 1 par les numéros
   relevés aux étapes 1 et 3.
5. Bouton **Arrêter la sortie** ou `Ctrl+Alt+F12`, puis `.\vector-verify liste` : l'état initial est revenu. VECTOR repasse en Analyse.

## 3. Masquer la manette aux jeux

Inutile pour l'essai avec `vector-verify`. Avec un jeu, sans masquage, il verra sans doute deux manettes et peut réagir deux fois. HidHide : <https://github.com/nefarius/HidHide/releases>.

Dans « HidHide Configuration Client » :

1. Onglet *Applications* : ajouter `VECTOR.exe`, et Synapse s'il est utilisé. Sans cela, VECTOR perd aussi la manette.
2. Onglet *Devices* : cocher **uniquement** la vraie manette.
3. Cocher « Enable device hiding », puis rebrancher la manette.

**Contrôle décisif** : `vector-verify` n'est pas dans la liste, il voit donc la même chose qu'un jeu. Avec la sortie active,
`.\vector-verify liste` ne doit montrer qu'**une** manette. S'il en montre deux, le masquage ne marche pas sur ce PC :
revenir en arrière et ne pas utiliser la sortie en jeu.

## 4. Restaurer

| Situation | Action |
|---|---|
| Arrêt normal | **Arrêter la sortie**, `Ctrl+Alt+F12`, ou fermer VECTOR |
| VECTOR a planté | Windows ferme la connexion au pilote, qui retire la manette virtuelle. Contrôler avec `.\vector-verify liste`. |
| Une manette virtuelle reste visible | Redémarrer Windows |
| La vraie manette est invisible partout | Décocher « Enable device hiding » dans HidHide, puis rebrancher la manette |
| Tout retirer | Décocher le masquage, puis désinstaller HidHide et ViGEmBus dans « Applications installées », et redémarrer |

Après un arrêt anormal en sortie active, VECTOR redémarre en lecture seule et le signale.

## Problème connu

« Emplacement de la manette virtuelle introuvable. La sortie reste inactive pour éviter une boucle. Exportez un diagnostic pour le signaler. »

Windows attribue un emplacement à chaque manette. Si VECTOR ne sait pas lequel est le sien, il pourrait relire sa propre sortie
comme si c'était votre geste : il préfère ne pas démarrer. Le cas a été vu sur un PC avec ViGEmBus 1.22.0 et sans HidHide.

Depuis la 0.3.0, VECTOR cherche plus longtemps et de plusieurs façons. C'est vérifié en simulation, **pas encore sur le PC concerné**. Si le message
revient, réessayez une fois, puis **Diagnostic**, **Exporter**, et joignez `diagnostic.json` à un
[signalement](https://github.com/Vylllixis/VECTOR/issues/new/choose).
