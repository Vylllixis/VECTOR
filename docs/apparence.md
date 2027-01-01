# Apparence

**Paramètres**, **Apparence**. Chaque choix s'applique tout de suite, graphiques et barre de titre compris, et reste d'une fois sur l'autre.

<img src="images/themes.png" width="760" alt="Page Paramètres : le choix du thème et de la couleur d'accent, ici en Nuit violette.">

## Thèmes

| Thème | Fond |
|---|---|
| **VECTOR** | Bleu nuit, celui de départ |
| **Noir** | Noir pur, pour les écrans OLED ou une pièce sombre |
| **Graphite** | Gris neutre, sans teinte |
| **Nuit violette** | Violet très sombre |
| **Clair** | Blanc et gris froid, pour une pièce lumineuse |
| **Sable** | Clair et chaud |
| **Selon Windows** | VECTOR ou Clair, d'après le mode des applications choisi dans Windows |

Avec un **thème de contraste** de Windows, ce sont les couleurs de Windows qui s'affichent, sauf dans les graphiques.

<img src="images/stick-lab-clair.png" width="760" alt="Le Stick Lab avec le thème Clair.">

## Couleur d'accent

Elle colore l'entrée du stick, les boutons principaux et la sélection. Six couleurs sont proposées ; la dernière pastille ouvre un choix libre.
Une couleur trop proche du fond est éclaircie ou assombrie à l'écran, juste assez pour se lire. Votre choix est gardé tel quel.

Sur les graphiques, la couleur n'est jamais le seul repère : l'entrée est un anneau ou un trait en tirets, la sortie un losange ou un trait épais.

## Ajouter un thème

Les couleurs sont dans [`ui/src/lib/themes.json`](../ui/src/lib/themes.json), lu par l'interface et par la fenêtre Windows. Ajoutez une entrée,
puis son identifiant à `THEMES` dans [`store.rs`](../crates/vector-engine/src/store.rs). Les tests refusent un thème dont un texte ou un contour se lit mal
(contraste de 4,5 pour les textes et de 3 pour les contours).
