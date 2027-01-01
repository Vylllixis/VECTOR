# Mesures

Relevées le 29 décembre 2026 sur un PC portable i7-13650HX, RTX 5070 Laptop, écran 165 Hz, Windows 11, version 0.2.0
optimisée sauf mention contraire. Aucune n'est une latence physique : il faudrait filmer ou instrumenter la manette.

| Mesure | Valeur | Conditions |
|---|---|---|
| Calcul seul, profil Rocket League Square | moyenne 64 ns, P99 88 ns | `cargo bench`, lots de 16 |
| Calcul seul, profil Precision | moyenne 93 ns, P99 150 ns | Idem ; pire lot 51 µs, dû au système |
| Calcul dans l'application | médiane 0,6 µs, P99 2,4 µs | Simulation, 11 s |
| Intervalle de lecture à 1 000 Hz | médiane 1,02 ms, P99 1,50 ms, maximum 2,5 ms | Idem |
| Affichage du Stick Lab | 165 images/s, P99 6,5 ms | 800 images |
| Processeur, accueil au repos | 15 % d'un cœur logique | 9 s |
| Processeur, Stick Lab animé | 95 à 108 % d'un cœur logique sur 20, dont VECTOR.exe 6 à 9 % | 11 s, instrumentation comprise |
| Processeur, accueil en 3D animée | 78 % d'un cœur logique | 9 s |
| Processeur, fenêtre réduite | 0,6 à 3,3 % d'un cœur logique | Deux fois 11 s |
| Mémoire privée | 435 Mo au total, dont VECTOR.exe 8 Mo | 11 s ; le reste est WebView2 |
| Connexions réseau | aucune | Fenêtre visible puis réduite, environ une minute. Mesuré avant la 0.9.0, sans la recherche de mise à jour, que cet essai n'active pas |

À refaire : `node ui/e2e/mesures.mjs <vector.exe>` et `cargo bench -p vector-core`. Boucle sous processeur saturé :
`cargo run --release -p vector-engine --example cadence`.

## Lecture quand le processeur est saturé

Relevé le 1er janvier 2027 sur une machine virtuelle de GitHub à 2 cœurs, 5 s par ligne, quatre fils qui calculent sans
arrêt. Attente de 1 ms seule, sans manette ni sortie. Ces chiffres comparent des réglages : ils ne prédisent pas un PC de jeu.

| Priorité du fil de lecture | Charge de priorité normale | Charge de priorité relevée |
|---|---|---|
| Normale | médiane 54 ms, maximum 71 ms | médiane 50 ms, maximum 73 ms |
| Relevée (jusqu'à la 0.5.0) | médiane 1,5 ms, maximum 9,5 ms | médiane 51 ms, maximum 69 ms |
| La plus haute de la classe normale (ensuite) | médiane 1,5 ms, maximum 2,0 ms | médiane 1,5 ms, maximum 2,3 ms |

**Jamais mesuré :** sortie réelle, endurance de plusieurs heures, manette sans fil, autres PC. Les essais qui demandent une
main sur la manette sont listés dans [essais-manuels.md](essais-manuels.md).
