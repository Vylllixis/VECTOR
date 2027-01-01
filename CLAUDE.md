# VECTOR : conventions

Lire `docs/architecture.md`, `docs/decisions.md` et `CONTRIBUTING.md` avant de modifier.

## Commandes

- Interface, dans `ui/` : `npm run check`, `npm test`, `npm run build`. **Construire l'interface avant l'application**, qui l'embarque.
- Rust : `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all`.
- Mesures de calcul : `cargo bench -p vector-core`.
- Bout en bout : `node ui/e2e/run.mjs <vector.exe> [dossier de captures]`. VECTOR doit être fermé.
- Coût, mémoire et connexions : `node ui/e2e/mesures.mjs <vector.exe optimisé>`, environ une minute.
- `tools/vector-verify` est un projet séparé, avec son propre `Cargo.lock`.
- Après un changement de dépendance : `node tools/licences/generer.mjs`.
- Installateur : `npm run installateur` dans `ui/`, après `vector-verify` en mode optimisé. Ne l'essayer que sur une machine jetable (`tools/installateur/essai.ps1`).
- Version : `node tools/version.mjs [x.y.z]`. Captures : `node ui/e2e/captures.mjs <vector.exe>`.

## Règles

- Français pour l'interface, la documentation et les commentaires.
- Aucun réseau hors la mise à jour demandée à GitHub (`maj.rs`), aucune télémétrie, aucune élévation, aucune installation de pilote par l'application.
- Aucune macro, aucun turbo, aucun accès à la mémoire ou aux fichiers d'un jeu.
- La simulation n'est jamais transmise. La sortie démarre toujours inactive et sur action explicite.
- `vector-core` reste pur. Toute API Windows passe par `io.rs`, `win.rs`, `xinput.rs` ou `vigem.rs`.
- Tout `unsafe` porte une justification. Aucune allocation dans le traitement d'un échantillon.
- Le profil neutre rend l'entrée exacte : ne jamais affaiblir ce test.
- Tout nouveau chemin qui abandonne la manette ou la sortie passe par `forget()` ou `release_output()`, avec un test.
- Les données restent dans `%LOCALAPPDATA%\VECTOR`, le programme ailleurs. Aucune mise à jour ne les modifie sans copie.
- Ne pas lisser une mesure pour embellir un graphique.
- Ne jamais présenter un résultat simulé comme mesuré sur une manette.
- Un changement de format de profil impose d'incrémenter `SCHEMA` et de prévoir la migration.
