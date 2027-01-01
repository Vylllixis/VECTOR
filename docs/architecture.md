# Architecture

VECTOR lit la manette mille fois par seconde, transforme chaque lecture, l'affiche et, si vous l'avez demandé, la transmet.
La lecture tourne dans son propre fil, prioritaire : elle est conçue pour ne pas attendre l'affichage.

```mermaid
flowchart LR
  M[Manette] -->|XInput| L[Lecture]
  S[Signal simulé] --> L
  L --> C[Calcul du profil]
  C --> V[Interface]
  C -.->|sortie active seulement| G[ViGEmBus]
  G -.-> J[Jeu]
```

## Le trajet du signal

Chaque stick traverse les mêmes étapes, dans cet ordre : centrage, filtre, rotation, aimant d'angle, zone morte, courbe, forme,
sensibilité, limites. Le détail et les formules sont dans [Mathématiques](mathematiques.md).

Deux garanties sont testées : le profil Native rend **exactement** l'entrée, et le fond du Stick Lab est calculé par le même code
que la sortie, pour une position tenue. Bruit, lissage et dérive, qui dépendent du temps, n'y figurent pas.

## Les morceaux

| Dossier | Rôle | Technologie |
|---|---|---|
| `crates/vector-core` | Le calcul, sans Windows, ni fichiers, ni horloge | Rust |
| `crates/vector-engine` | Lecture, boucle, sortie, fichiers | Rust, API Windows |
| `src-tauri` | Fenêtre, commandes exposées à l'interface, installateur | Tauri |
| `ui` | Interface | Svelte, TypeScript, three.js pour la 3D |
| `tools/vector-verify` | Contrôle indépendant : aucun code commun avec VECTOR | Rust |

Remplacer la lecture ou la sortie revient à écrire un `Input` ou un `Output` (`io.rs`). Les tests s'en servent pour brancher une
fausse manette et une fausse sortie.

## Pourquoi ces choix

- **Rust** pour le trajet du signal : aucune pause de ramasse-miettes, aucune allocation par lecture.
- **Calcul pur et séparé** : même entrée, même résultat, donc tout se teste sans manette.
- **Tauri** plutôt qu'un navigateur embarqué : l'installateur pèse environ 8 Mo, car Windows 11 fournit déjà WebView2.
- **L'interface vient chercher la dernière image** au lieu de recevoir mille messages par seconde.
- **Un outil de contrôle à part** : une erreur commune aux deux programmes passerait inaperçue.

Les autres arbitrages, avec leurs contreparties, sont dans [Décisions](decisions.md). L'étude de départ est conservée dans
[Faisabilité](recherche/faisabilite.md).

## La boucle

Un fil prioritaire lit, transforme, transmet, puis publie le dernier état sous un verrou court. Cadence : 1 000 Hz par défaut, de 250
à 2 000 au choix, 20 Hz sans manette, après 2 s de réessais toutes les 4 ms. Il attend sur un minuteur haute résolution, sans tourner à vide. Les statistiques gardent
tout dans des tampons bornés ; seul l'affichage est allégé.

## Sûreté de la sortie

| Risque | Réponse |
|---|---|
| Bouton resté enfoncé | Neutre envoyé à la perte de la manette, au changement d'emplacement ou de mode, à l'arrêt |
| Relire sa propre sortie | L'emplacement virtuel est exclu de la lecture. L'activation exige l'accord du pilote et de Windows sur l'emplacement ; sinon VECTOR envoie deux positions minuscules du stick, moins de 1 %, et les relit. Sans certitude après 5 s, la sortie ne démarre pas, sauf si le pilote nomme un emplacement où Windows ne montre aucune manette : il est alors exclu de la lecture |
| Mauvaise manette reprise | Après une perte, les emplacements déjà occupés ne sont pas repris d'office |
| Erreur d'envoi ou erreur interne | Manette virtuelle retirée, retour en lecture seule, message |
| Activation trop lente | Refusée si la connexion au pilote dépasse 2 s. Après 10 s en tout, l'échec est annoncé et la sortie ne démarre plus |
| Veille | Sortie coupée : Windows peut réattribuer les emplacements |
| Session quittée | Changement d'utilisateur ou bureau à distance fermé : sortie coupée en deux secondes environ. Pas après un simple verrouillage |
| Fermeture de la fenêtre | Sortie coupée avant de détruire l'affichage, qui peut être lent. Une relance attend la fin de l'ancien VECTOR, dix secondes au plus |
| Plantage | Windows ferme la connexion, le pilote retire la manette ; VECTOR redémarre en lecture seule |
| Simulation envoyée à un jeu | Impossible : la sortie exige une vraie manette |

## Données

JSON versionné, 256 Kio au plus pour un profil, dont les champs inconnus sont refusés. Chaque écriture passe par un fichier temporaire puis un remplacement :
une coupure laisse l'ancien ou le nouveau, jamais un mélange. Un fichier illisible est mis de côté, jamais supprimé.
Hors reprise d'un ancien dossier, qui ne remplace rien, profils et paramètres s'écrivent par `Store::put` seulement : si le contenu sur le disque n'est pas celui que VECTOR connaît, il est
d'abord mis de côté.

## Vie privée

- Une seule connexion : `maj.rs` demande à GitHub la dernière version, au démarrage (réglable) ou sur demande, et la télécharge sur clic. Ni cookie, ni identifiant.
  Le fichier n'est écrit que si sa taille et son SHA-256 sont ceux annoncés par GitHub. Cela écarte un fichier abîmé, pas un compte GitHub piraté.
- L'interface n'a aucun réseau : contenu embarqué, politique de contenu stricte. WebView2 se connectait de lui-même à un
  service Microsoft ; ces services sont coupés dans `main.rs`, à recontrôler quand Windows met WebView2 à jour.
- L'interface n'a accès qu'aux commandes de `commands.rs`, ni aux fichiers ni au système.
- L'arrêt d'urgence est un raccourci déclaré à Windows : aucune frappe n'est interceptée.
- L'activation automatique lit seulement les noms des exécutables de votre session Windows. Pour proposer un nom, VECTOR regarde aussi
  lesquels ont une fenêtre visible. Aucun programme n'est ouvert, aucun titre n'est lu.
