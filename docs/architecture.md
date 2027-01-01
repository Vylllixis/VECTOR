# Architecture

```
ui/ (Svelte, TypeScript)          src-tauri/ (application)
  affichage, édition     <------>   commandes, fenêtre, profil automatique
                          invoke        |
                                        v
                               crates/vector-engine
                                 engine.rs : fil dédié
                                 io.rs     : contrats Input et Output
                                 xinput.rs : lecture      vigem.rs : sortie
                                 win.rs    : minuteur, raccourci, périphériques
                                 store.rs  : fichiers
                                        |
                                        v
                               crates/vector-core : calcul pur, sans Windows
tools/vector-verify : outil indépendant, aucun code commun
```

## Règles

- `vector-core` ne connaît ni Windows, ni les fichiers, ni l'heure. Même entrée, même résultat.
- Remplacer une API de lecture ou de sortie revient à écrire un `Input` ou un `Output`. Les tests utilisent cette
  frontière avec une fausse manette et une fausse sortie.
- `vector-verify` ne doit jamais dépendre de VECTOR : une erreur commune passerait inaperçue.

## Boucle du moteur

Un fil prioritaire lit, transforme, transmet, puis publie le dernier état sous un verrou court. Cadence : 1 000 Hz par
défaut, 250 à 2 000 au choix, 20 Hz sans manette. Il attend sur un minuteur haute résolution, sans boucle active.

L'interface demande une trame par image affichée, une seule à la fois. À 8 000 Hz ou fenêtre masquée, elle ne reçoit
jamais chaque rapport : la trajectoire est réduite pour l'affichage, les statistiques gardent tout dans des tampons bornés.

## Vue 3D

`tools/manette3d/construire.py` construit la manette dans Blender et écrit `ui/src/assets/manette.glb` (8 Mo, embarqué).
`ui/src/lib/pad3d.ts` l'affiche avec three.js. Ce code et le modèle ne sont chargés que si la vue est ouverte, et l'image n'est redessinée
que si une valeur ou la caméra change. Les pièces prennent directement la position reçue, sans interpolation. Si WebGL échoue, retour au dessin 2D.

Reconstruire : `blender -b --factory-startup -P tools/manette3d/construire.py -- ui/src/assets/manette.glb [dossier d'images]`, Blender 5.3.1, environ une minute.

## Sûreté de la sortie

| Risque | Réponse |
|---|---|
| Sortie relue comme entrée | L'emplacement virtuel est exclu de la recherche et refusé en sélection manuelle ; s'il reste inconnu, la sortie ne démarre pas |
| Bouton resté enfoncé | Neutre envoyé à la perte de la manette, au changement d'emplacement, à l'arrêt, au changement de mode |
| Mauvaise manette reprise | Après une perte, les emplacements déjà occupés ne sont pas repris d'office |
| Erreur d'envoi | Retrait de la manette virtuelle, retour en lecture seule, message |
| Activation trop lente | Après 10 s, l'échec est annoncé et la sortie ne démarre plus |
| Veille | Sortie coupée : Windows peut réattribuer les emplacements |
| Erreur interne du moteur | Manette virtuelle retirée, retour en lecture seule, message |
| Plantage | Le pilote retire la manette quand Windows ferme la connexion ; un témoin fait redémarrer en lecture seule |
| Simulation envoyée à un jeu | Impossible : la sortie exige une manette réelle |

## Stockage

JSON versionné (`schema: 2`, version 1 convertie à la lecture), champs inconnus refusés, 256 Kio au plus. Écriture dans un fichier temporaire puis
remplacement. Un fichier illisible est mis de côté, jamais supprimé. Vingt versions par profil. `Native` est en lecture seule.

## Sécurité

- Aucun réseau : politique de contenu stricte, ressources embarquées, aucun module réseau de Tauri. WebView2 se
  connectait au service de compte Microsoft (OneAuth) quand la fenêtre était réduite : cette fonction et les services
  d'arrière-plan sont coupés dans `main.rs`. **À recontrôler avec `ui/e2e/mesures.mjs` après une mise à jour de WebView2**,
  que Windows actualise seul.
- L'interface n'a accès qu'aux commandes de `commands.rs`, sans accès direct aux fichiers ni au système.
- Profils automatiques : seuls les noms d'exécutables sont lus. Aucun processus n'est ouvert.
- Raccourci d'urgence enregistré par `RegisterHotKey` : pas de crochet clavier.
