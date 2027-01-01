<div align="center">

# VECTOR

**Réglez la réponse de votre manette, et voyez exactement ce que ça change.**

<img src="docs/images/stick-lab.png" width="860" alt="Le Stick Lab de VECTOR : la position du stick, la sortie calculée, et les réglages à droite.">

<br>

<a href="https://github.com/Vylllixis/VECTOR/releases/latest"><img src="docs/images/telecharger.svg" width="300" alt="Télécharger VECTOR pour Windows"></a>

Windows 11, 64 bits. Gratuit, sans compte et sans télémétrie.

</div>

## Ce que vous pouvez faire

- **Voir** en direct ce que le stick envoie et ce que votre réglage en fait.
- **Régler** zones mortes, courbes, forme de sortie, gâchettes et boutons.
- **Garder le stick droit** : l'aimant d'angle cale sur l'axe un geste presque droit.
- **Regarder votre stick pendant une partie** : la vue compacte reste devant un jeu en mode fenêtré.
- **Enregistrer** des profils, les comparer, reprendre une seule partie d'un autre, et les partager par un code à coller.
- **Tout sauvegarder** dans un fichier, pour changer de PC ou garder une copie.
- **Vérifier** sa manette : précision du stick, décalage du centre au fil du temps, appuis doubles d'un bouton usé.
- **Transmettre aux jeux** par une manette virtuelle, si vous installez le pilote. C'est expérimental.

VECTOR est pensé pour la Razer Wolverine V4 Pro. Les autres manettes XInput devraient être lues, mais n'ont pas été essayées.

## Installer

1. Téléchargez `VECTOR-Setup` depuis [la dernière version](https://github.com/Vylllixis/VECTOR/releases/latest) et ouvrez-le.
2. Si Windows affiche un avertissement, c'est que VECTOR n'est pas signé : [que faire ?](docs/installation.md#avertissement-de-windows)
3. Branchez la manette en USB et lancez VECTOR.

Pas de manette sous la main ? Le mode **Simulation** permet de tout essayer.

## Aperçu

| | |
|---|---|
| <img src="docs/images/accueil.png" alt="Accueil : la manette en 3D suit vos gestes."> | <img src="docs/images/courbes.png" alt="Éditeur de courbe à points libres."> |
| La manette en 3D suit vos gestes | La courbe se dessine point par point |
| <img src="docs/images/themes.png" alt="Choix du thème et de la couleur d'accent, en Nuit violette."> | <img src="docs/images/stick-lab-clair.png" alt="Le Stick Lab avec le thème Clair."> |
| Six thèmes, et la couleur de votre choix | Le même Stick Lab, en clair |
| <img src="docs/images/suivi.png" alt="Page Calibration : suivi d'un stick, avec deux mesures d'exemple."> | <img src="docs/images/comparer.png" alt="Comparaison de deux profils, avec les boutons pour reprendre une partie."> |
| Le centre du stick, suivi dans le temps (mesures d'exemple) | Comparer deux profils, et n'en reprendre qu'une partie |

## À savoir

- **Régler ne change rien en jeu** tant que la sortie n'est pas activée. Elle demande le pilote ViGEmBus, que VECTOR n'installe jamais.
- **N'utilisez pas la sortie en ligne.** Aucune position officielle des éditeurs n'a été trouvée sur les manettes virtuelles.
- **La sortie est expérimentale.** Sur au moins un PC, elle refuse de démarrer. [Détails](docs/sortie.md)
- Les boutons arrière M1 à M6 sont invisibles pour Windows : associez-les à un bouton standard dans Synapse.

## Aller plus loin

[Installation](docs/installation.md) · [Prise en main](docs/prise-en-main.md) · [Profils](docs/profils.md) · [Boutons](docs/boutons.md) · [Apparence](docs/apparence.md) · [Sortie vers les jeux](docs/sortie.md) · [Dépannage](docs/depannage.md)

Sous le capot : [Architecture](docs/architecture.md) · [Mathématiques](docs/mathematiques.md) · [Mesures](docs/mesures.md) · [Contribuer](CONTRIBUTING.md) · [Journal des versions](CHANGELOG.md)

---

<sub>Fait par Théo Moitrier-Cabodi, avec l'aide de Claude et, plus ponctuellement, de ChatGPT.
Tous droits réservés. Composants tiers : [licences](docs/LICENCES-TIERS.txt).
VECTOR n'est affilié ni à Razer, ni à Microsoft, ni à un éditeur de jeu.</sub>
