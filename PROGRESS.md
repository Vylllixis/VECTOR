# Avancement

Dernière mise à jour : 29 décembre 2026.

| Module | État |
|---|---|
| Faisabilité, sources et essais | Fait |
| `vector-core` : calcul, profils, calibration | Fait |
| `vector-engine` : lecture XInput, moteur, stockage | Fait, lecture réelle vérifiée manette au repos |
| Sortie ViGEmBus | Codée, testée avec une doublure ; pilote absent, jamais essayée en vrai |
| Application et interface, neuf pages | Fait |
| `vector-verify` | Fait ; stick en mouvement et deux manettes non essayés |
| Documentation, scripts, archive | Fait |
| Revue indépendante | Faite : 18 défauts corrigés ; les manques qui demandent un pilote ou une main sur la manette restent dans `TEST_REPORT.md` |

## Tests exécutés sur Windows 11

| Test | Résultat |
|---|---|
| `cargo test --workspace --locked` | 57 réussis : 31 calcul, 26 moteur et stockage |
| `cargo test --locked` dans `tools/vector-verify` | 12 réussis |
| `npm run check`, `npm test` | 0 erreur ; 4 réussis |
| `cargo clippy -- -D warnings`, `cargo fmt --check` | Propre |
| `node ui/e2e/run.mjs` sur la version portable | 26 vérifications réussies dans la vraie application |
| Archive extraite dans un dossier vierge | Version portable lancée ; reconstruction complète et tous les tests ci-dessus réussis (hors analyse statique Rust) |
| `npm audit` | Aucune vulnérabilité connue |

## Mesures

PC portable i7-13650HX, RTX 5070 Laptop, écran 165 Hz, version optimisée. **Ce n'est pas le PC principal i5-13400F.**

| Mesure | Valeur | Conditions |
|---|---|---|
| Calcul seul, profil Rocket League Square | moyenne 64 ns, P99 88 ns | Banc `cargo bench`, moyennes de lots de 16 |
| Calcul seul, profil Precision | moyenne 93 ns, P99 150 ns | Idem ; pire lot 51 µs, dû au système |
| Calcul dans l'application | médiane 0,6 µs, P99 2,4 µs | Simulation, 11 s |
| Intervalle de boucle à 1 000 Hz | médiane 1,02 ms, P99 1,50 ms, maximum 2,5 ms | Idem |
| Affichage du Stick Lab | 165 images/s, P99 6,5 ms | 800 images |
| Processeur, Stick Lab animé | 95 % d'un cœur logique sur 20, dont VECTOR.exe 6 % | 11 s, instrumentation comprise |
| Processeur, accueil au repos | 15 % d'un cœur logique | 9 s |
| Processeur, fenêtre réduite | 0,6 à 3,3 % d'un cœur logique | Deux fois 11 s |
| Mémoire privée | VECTOR.exe 8 Mo stables ; WebView2 279 Mo au départ, puis 343 à 373 Mo | Simulation, Stick Lab visible, 8 minutes |
| Connexions distantes | aucune | Fenêtre visible puis réduite, environ une minute |

## Non fait ici

Sortie réelle, HidHide, sticks en mouvement, vibrations, veille, dongle, Rocket League, endurance de plusieurs heures,
mesures sur l'i5-13400F et sur le second PC. Tout est décrit dans `TEST_REPORT.md`.

**Obstacle :** pilote ViGEmBus absent, son installation revient à l'utilisateur.
**Prochaine action :** parties A et B de `TEST_REPORT.md`, manette en main.
