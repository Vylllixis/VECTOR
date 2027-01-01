# Contribuer

Un bug, une idée, une question : [ouvrez un signalement](https://github.com/Vylllixis/VECTOR/issues/new/choose). Un essai sur une
manette ou un PC que nous n'avons pas est déjà une vraie aide.

VECTOR n'a pas encore de licence publique. Avant d'écrire du code, parlez-en dans un signalement.

## Compiler

Il faut Windows, [Rust](https://rustup.rs) avec les « Build Tools for Visual Studio » (charge C++), et Node.js 26.
L'interface se construit **avant** l'application, qui l'embarque. Si PowerShell refuse `npm`, utilisez l'Invite de commandes.

```
cd ui
npm ci
npm run build
cd ..
cargo run --release -p vector
```

L'installateur, `VECTOR_x.y.z_x64-setup.exe` dans `target\release\bundle\nsis` (renommé `VECTOR-Setup-x.y.z.exe` à la publication) :

```
cd tools\vector-verify
cargo build --release --locked
cd ..\..\ui
npm run installateur
```

## Vérifier

| Quoi | Commande |
|---|---|
| Interface | dans `ui` : `npm run check`, `npm test` |
| Calcul et moteur | `cargo test --workspace --locked` |
| Style et analyse | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` |
| Parcours complet, VECTOR fermé | `node ui/e2e/run.mjs target/release/vector.exe` |
| Coût, mémoire, réseau | `node ui/e2e/mesures.mjs target/release/vector.exe` |
| Captures de la documentation | `node ui/e2e/captures.mjs target/release/vector.exe` |

Pour le parcours complet, débranchez les manettes et n'utilisez pas un terminal administrateur : WebView2 y ferme le port
de débogage.

`tools/vector-verify` est un projet séparé : ses tests et `cargo clippy --all-targets -- -D warnings` se lancent dans son dossier.

## Règles du projet

- Aucun réseau hors la mise à jour (`maj.rs`), ni télémétrie, ni droits administrateur, ni pilote installé par VECTOR.
- Ni macro, ni turbo, ni accès à un jeu, ni contournement d'anti-triche.
- Une mesure n'est jamais embellie, et un résultat simulé n'est jamais présenté comme mesuré.
- Le profil neutre rend l'entrée exacte : ce test ne s'affaiblit pas.
- Français dans l'interface, la documentation et les commentaires.

## Branches et versions

`main` contient les versions publiées, `develop` le travail en cours. Une branche par changement (`feature/…`, `fix/…`, `docs/…`),
depuis `develop`. Messages en français : gitmoji puis [Conventional Commits](https://www.conventionalcommits.org/fr/).

Publier une version :

1. Branche `release/x.y.z`, `node tools/version.mjs x.y.z`, section datée dans `CHANGELOG.md`. Le push lance une répétition complète.
2. Fusion dans `main`, tag annoté `vx.y.z`. Le push du tag construit, essaie et publie l'installateur.
3. Fusion dans `develop`.
