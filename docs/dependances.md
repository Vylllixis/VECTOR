# Dépendances

Versions exactes : `Cargo.lock`, `tools/vector-verify/Cargo.lock`, `ui/package-lock.json`.
Liste complète et textes : [LICENCES-TIERS.txt](LICENCES-TIERS.txt), produite par `tools/licences/generer.mjs`.

## Embarquées dans l'application

| Composant | Version | Source | Licence | Rôle | Risque et entretien |
|---|---|---|---|---|---|
| tauri, wry, tao | 2.13.1, 0.58.2, 0.38.0 | crates.io, tauri-apps | Apache-2.0 ou MIT (tao : Apache-2.0) | Fenêtre et pont avec l'interface | Actif. Module réseau non compilé |
| webview2-com | 0.39.1 | crates.io | MIT | Accès à WebView2 | Actif |
| WebView2Loader.dll | 1.0.3800.47 | Microsoft, NuGet | BSD à 3 clauses | Charge WebView2 | Signature Microsoft valide, SHA-256 identique au paquet NuGet |
| windows-sys | 0.101.0 | Microsoft | MIT ou Apache-2.0 | API Windows | Actif |
| vigem-client | 0.1.4 | crates.io | MIT | Dialogue avec ViGEmBus | **Inactif depuis 2022**, petit et remplaçable |
| serde, serde_json | 1.0.230, 1.0.157 | crates.io | MIT ou Apache-2.0 | JSON | Actif |
| svelte | 5.63.0 | npm | MIT | Interface | Actif |
| three | 0.188.0 | npm | MIT | Vue 3D, chargée à la demande | Actif |
| @tauri-apps/api | 2.13.0 | npm | Apache-2.0 ou MIT | Appels vers Rust | Actif |

Quelques composants de Tauri sont sous **MPL-2.0** : utilisés sans modification, leurs sources sont sur crates.io aux
versions indiquées. Les bibliothèques d'exécution GCC et MinGW-w64 sont liées sous leurs exceptions habituelles.

Tous s'exécutent avec les droits de l'utilisateur. Police : Segoe UI, déjà dans Windows, non redistribuée.
Icônes, dessin et modèle 3D de la manette : créés pour VECTOR, sans fichier de Razer. Razer, Wolverine et le logo Xbox sont des marques
de leurs propriétaires, reproduites pour un usage privé : **les retirer avant toute diffusion publique**.

## Construction seulement

| Outil | Version | Source |
|---|---|---|
| Rust | 1.101.0, `x86_64-pc-windows-gnu` | static.rust-lang.org |
| Node.js | 26.15.1 | nodejs.org |
| w64devkit | 2.12.1 | github.com/skeeto/w64devkit |
| Blender (modèle 3D seulement) | 5.3.1 portable | download.blender.org, GPL-3, non redistribué |
| Vite, TypeScript, svelte-check, Vitest | voir `ui/package-lock.json` | npm |

Archives vérifiées par SHA-256. `npm audit` au 29 décembre 2026 : aucune vulnérabilité connue. Les crates Rust n'ont pas
été confrontées à la base RustSec.

## Fournies par l'utilisateur, jamais incluses

| Pilote | Version | Licence | Privilèges | Risque |
|---|---|---|---|---|
| ViGEmBus | 1.22.0 | BSD à 3 clauses | Noyau, administrateur à l'installation | Archivé en 2023 |
| HidHide | 1.5.230 | MIT | Noyau, administrateur à l'installation | Masquage peu fiable avec XInput |

## Droits sur VECTOR

Projet privé, tous droits réservés. Aucune licence publique n'est accordée.
