# Mathématiques

Axes normalisés dans [−1, 1], Y vers le haut, calcul en `f64`. Source : `crates/vector-core/src`.

## Conversion

XInput donne −32 768 à +32 767. Négatif : v/32 768. Positif : v/32 767. L'aller-retour est exact pour les 65 536 valeurs :
le profil neutre rend donc l'entrée bit à bit, diagonales comprises. Gâchettes : v/255.

## Ordre des transformations

1. **Centre.** d = v − c, puis d/(1−c) si d ≥ 0, d/(1+c) sinon. ±1 reste atteignable.
   Compensation de drift facultative : moyenne exponentielle (constante de temps 2 s, limitée à ±0,1), mise à jour
   seulement près du centre. *Un stick tenu longtemps près du centre est lentement absorbé ; relâché, il
   donne alors une légère sortie opposée (jusqu'à 10 %), qui s'efface en quelques secondes.*
2. **Bruit.** La valeur est retenue tant qu'elle ne s'écarte pas du seuil. Sans retard, mais par petits pas.
   Au relâchement, un écart inférieur au seuil peut rester ; au retour dans la zone morte, la valeur courante passe toujours.
3. **Lissage.** p ← p + (v−p)(1−e^(−dt/τ)). Retard d'environ τ sur une rampe. 0 par défaut.
   Stick revenu au centre, un résidu sous 0,001 est mis à zéro : environ 7τ après un relâchement complet.
4. **Rotation**, puis **aimant d'angle** (désactivé par défaut). Avec δ l'écart entre la direction du stick et la plus proche des 4 ou 8
   directions, w l'angle calé et b la transition : δ' = 0 si |δ| ≤ w ; δ' = signe(δ)·(|δ|−w)·(w+b)/b si w < |δ| < w+b ; δ' = δ au-delà.
   La norme est conservée. Sur un axe calé, l'autre axe vaut exactement 0. La réponse reste continue, mais les directions proches de
   l'axe sont comprimées : la transition multiplie la vitesse angulaire par (w+b)/b. w et b valent 30° au plus chacun,
   et w + b ne dépasse pas la moitié du secteur (45° ou 22,5°).
5. **Zones mortes.** m = (r − R_int)/(R_ext − R_int), dans la direction θ. En mode axial, chaque axe est traité seul :
   la zone est une croix de largeur constante, |x| < R_int ou |y| < R_int, qui touche les quatre bords.
   Horizontal et vertical différents : ellipse. Extérieure : R_ext = R_limite·(1 − (ox·cos²θ + oy·sin²θ)).
6. **Courbe.** f(m), avec m limité à 1.
7. **Forme.** Sortie = R(θ)·f(m) dans la direction θ. En forme native, un dépassement de la limite d'entrée est conservé.
   **Anti-zone morte.** a + (R − a)·f. Une rampe S(m/rampe) évite le saut au départ ; à 0, la sortie saute à `a`. Refusée si elle atteint R.
   Par axe : a' + (1 − a')·|v| pour chaque composante v, avec a' = a·S(m·|cos θ|/rampe), ou |sin θ| pour la verticale.
8. **Sensibilité** par axe et globale.
9. **Limites et saturation.** Une borne par demi-axe : min(limite de la direction, saturation). « Par axe » coupe chaque axe,
   « angle conservé » réduit les deux ensemble.
10. **Inversion.**

## Carte de réponse

L'image de fond du Stick Lab n'est pas un dessin théorique : la vraie chaîne de calcul est évaluée sur 321 × 321 positions, sans filtres
temporels, puis chaque case est classée. **Morte** : sortie nulle. **Calée** : un axe annulé, ou direction ramenée à celle de l'aimant.
**Saturée** : limite atteinte. **Libre** : le reste. Précision du tracé : 1/160 de la course.

## Formes, R(θ) avec c = |cos θ|, s = |sin θ|

| Forme | R(θ) |
|---|---|
| Cercle | 1 |
| Carré | 1 / max(c, s) |
| **Hybride p** | (1 − p) + p / max(c, s) |
| Octogone | 1 / max(c, s, (c+s)/√2) |
| Losange | 1 / (c + s) |
| Ellipse | 1 / √((c/a)² + (s/b)²) |
| Superellipse | 1 / (cⁿ + sⁿ)^(1/n) |
| Carré arrondi | arête, puis arc de rayon q centré en (1−q, 1−q) |
| Libre | nœuds à angles réguliers, interpolation t²(3−2t), bouclée à 360° |

**Pourcentage cercle–carré.** p est la part du chemin parcouru par le rayon, dans chaque direction, entre le cercle et le
carré. Il ne change rien sur les axes. À 45° :

| p | Norme | Valeur par axe |
|---|---|---|
| 0 % | 1,000 | 0,707 |
| 25 % | 1,104 | 0,780 |
| 50 % | 1,207 | 0,854 |
| 75 % | 1,311 | 0,927 |
| 100 % | 1,414 | 1,000 |

**Axe et norme.** Chaque axe reste dans [−1, 1], mais √(x²+y²) peut atteindre 1,414 en diagonale.

## Courbes, intensité k

Exponentielle (e^(6kx)−1)/(e^(6k)−1) ; logarithmique, son inverse ; quadratique x+k(x²−x) ; cubique x+k(x³−x) ;
en S x+k(x²(3−2x)−x) ; progressive x^(1+2k) ; agressive x^(1/(1+2k)). k = 0 donne la droite.

Points : cubique d'Hermite avec pentes de Fritsch–Carlson, sans dépassement ni inversion entre points croissants.
Bézier : abscisses des poignées dans [0, 1], donc x(t) croissant, résolu par 40 dichotomies. Avec des ordonnées dans [0, 1], elle ne redescend jamais. Une courbe par points qui redescend
reste possible, avec un avertissement.

## Stabilité

Sortie nulle sous 10⁻¹² ; dénominateurs bornés ; NaN et infinis remplacés à l'entrée comme à la sortie.

## Calibration et mesures

- Centre : médiane par axe. Zone morte proposée : max(P99 du bruit, erreur de retour) × 1,25.
- Circularité : écart-type / moyenne des rayons maximaux sur 36 secteurs de 10°. Au moins 90 % doivent être parcourus.
- Un passage plus court de 15 % que ses deux bords (20 % au-delà de 20° de large) est signalé comme un creux, s'il tient dans quatre secteurs entiers (40 à 60° selon sa position). Il n'entre pas dans la zone morte extérieure proposée, mais ses bords en pente y entrent. Plus large, il compte comme la butée, avec un message.
- Erreur de retour : médiane du dernier quart de la capture. Une capture encore en mouvement, ou sans poussée, est refusée.
- Suivi : écart du centre = norme du centre mesuré. Sous 0,5 point entre deux dates, aucun sens n'est annoncé. Ce seuil est un choix, pas une mesure.
- Écart-type de population ; percentiles par interpolation linéaire.
- « États non lus » : sauts du compteur XInput. Ce compteur n'avance que si l'état change.
- Aucune de ces valeurs n'est une latence physique : il faudrait filmer ou instrumenter la manette.
