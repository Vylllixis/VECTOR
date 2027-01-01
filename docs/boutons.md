# Boutons

Page **Boutons** : voir ce que chaque bouton envoie, le remplacer par un autre, et repérer un contact usé.

<img src="images/boutons.png" width="760" alt="Page Boutons : l'état de chaque bouton, le nombre d'appuis et le bouton qui le remplace.">

## Remplacer un bouton

Dans la colonne **Devient**, choisissez le bouton envoyé à la place, ou **Désactivé**. L'effet se voit aussitôt dans **Sortie calculée**, en
Prévisualisation ou en Simulation. Les jeux ne le reçoivent que pendant la [sortie](sortie.md).

- Un bouton en remplace un autre, rien de plus : pas de macro, de répétition automatique ni d'enchaînement.
- Si plus aucun bouton n'envoie une action, VECTOR vous le dit.
- La flèche à droite d'une ligne rétablit ce bouton, **Rétablir l'ordre d'origine** les rétablit tous.
- Le réglage fait partie du profil : il s'enregistre et se [partage](profils.md) avec lui.

## Un bouton s'appuie deux fois tout seul

Un contact usé peut rebondir : un seul appui en donne deux. Pour le vérifier :

1. Passez en **Analyse**, manette branchée.
2. Cliquez **Recompter depuis zéro**.
3. Appuyez vingt fois sur le bouton, un appui à la fois.
4. Lisez la colonne **Appuis** : elle doit dire vingt.

VECTOR signale aussi tout réappui moins de 30 ms après un relâchement, avec le délai le plus court mesuré. Ce seuil est un choix de
VECTOR, pas une norme : un double appui volontaire et très rapide peut le franchir.

**Limites.** VECTOR ne voit que ce que la manette envoie. Un rebond plus court que l'intervalle entre deux envois lui échappe, et certaines
manettes filtrent déjà les leurs. VECTOR constate le défaut, il ne le corrige pas.

## Boutons que VECTOR ne voit pas

M1 à M6 d'une Wolverine V4 Pro et le bouton Xbox n'ont pas d'identifiant dans XInput. Associez M1 à M6 à un bouton standard dans Synapse :
ils apparaissent alors comme ce bouton.
