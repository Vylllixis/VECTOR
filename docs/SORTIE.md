# Sortie vers les jeux : installation, masquage, restauration

> **État.** Codée et testée avec une doublure. **Jamais essayée avec le vrai pilote**, absent du PC de développement.

## À savoir avant

- **ViGEmBus est archivé depuis novembre 2023.** Il est signé et encore répandu, mais une faille ou une
  incompatibilité future ne sera pas corrigée. C'est un pilote noyau, installé avec les droits administrateur.
- **Rocket League en ligne : autorisation non établie.** Aucune position officielle d'Epic ou de Psyonix n'a été
  trouvée. Se limiter à `vector-verify` et à l'entraînement hors ligne sans anti-triche.
- **HidHide peut échouer avec une manette XInput**, ce qui laisserait deux manettes visibles.
- Ne jamais désactiver l'intégrité de la mémoire, Secure Boot ou une autre protection pour faire marcher un pilote.

Sans pilote, les réglages de Synapse et du jeu restent la voie la plus simple.

## 1. Installer ViGEmBus

1. Créer un point de restauration Windows.
2. Télécharger la version 1.22.0 depuis <https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0>, et nulle part
   ailleurs. Le domaine `vigem.org` n'appartient plus à l'auteur.
3. Clic droit, Propriétés, Signatures numériques : le signataire doit être Nefarius Software Solutions.
4. Installer, redémarrer si demandé.
5. Dans VECTOR, **Diagnostic** doit indiquer ViGEmBus « Présent ».

## 2. Premier essai, sans jeu

1. `vector-verify liste` : noter l'emplacement de la Wolverine.
2. Dans VECTOR : **Prévisualisation**, profil `Rocket League Square`, puis « Sortie inactive » et activer.
3. `vector-verify liste` : un second emplacement est apparu.
4. `vector-verify comparer --entree 0 --sortie 1 --duree 20`, en tenant plusieurs directions.
5. `Ctrl+Alt+F12`, puis `vector-verify liste` : l'état initial est revenu.

## 3. Masquer la Wolverine aux seuls jeux

Facultatif, et utile seulement si le jeu réagit deux fois. HidHide : <https://github.com/nefarius/HidHide/releases>.

Dans « HidHide Configuration Client » :

1. Onglet *Applications* : ajouter `VECTOR.exe`, et Synapse s'il est utilisé. Sans cela, VECTOR perd aussi la manette.
2. Onglet *Devices* : cocher **uniquement** la Wolverine V4 Pro.
3. Cocher « Enable device hiding », puis rebrancher la manette.

**Contrôle décisif** : `vector-verify` n'est pas dans la liste, il voit donc la même chose qu'un jeu. Avec la sortie active,
`vector-verify liste` ne doit montrer qu'**une** manette. S'il en montre deux, le masquage ne marche pas sur ce PC :
revenir en arrière et ne pas utiliser la sortie en jeu.

## 4. Restaurer

| Situation | Action |
|---|---|
| Arrêt normal | `Ctrl+Alt+F12`, ou fermer VECTOR |
| VECTOR a planté | Windows ferme la connexion au pilote, qui retire la manette virtuelle. Contrôler avec `vector-verify liste`. |
| Une manette virtuelle reste visible | Redémarrer Windows |
| La Wolverine est invisible partout | Décocher « Enable device hiding » dans HidHide, puis rebrancher la manette |
| Tout retirer | Décocher le masquage, puis désinstaller HidHide et ViGEmBus dans « Applications installées », et redémarrer |

Après un arrêt anormal en sortie active, VECTOR redémarre en lecture seule et le signale.
