# Décisions techniques

| Décision | Raison | Contrepartie |
|---|---|---|
| Lecture par XInput | Voie native de la Wolverine en mode PC, lue réellement ici, sans pilote | Quatre manettes, pas de M1 à M6, pas de bouton Xbox |
| GameInput non retenu pour l'instant | Composant à redistribuer, gain non démontré sur cette manette | À mesurer si la cadence XInput déçoit |
| Pas de SDL3 | S'appuie sur les mêmes API, dépendance de plus | Pas de noms de manettes enrichis |
| Pas d'API Razer | Aucune API publique de réglage trouvée pour cette manette | Réglages internes à faire dans Synapse |
| Sortie par ViGEmBus | Seul pilote signé et libre qui expose une manette XInput sans service réseau local | Archivé en 2023, donc sans correctif |
| InputInjector écarté | Essayé : l'état injecté n'apparaît ni dans XInput ni dans Windows.Gaming.Input | Aucune sortie sans pilote |
| HidHide réglé par VECTOR pendant la sortie, jamais installé | Sans lui, Rocket League passe en écran partagé ; le réglage à la main était trop long | Une trace sur disque pour rendre la manette après un plantage ; une seule manette branchée |
| Tauri et Svelte | Exécutable léger, WebView2 déjà dans Windows 11, interface compilée | Un processus WebView2 consomme de la mémoire |
| Canvas pour les tracés rapides, SVG pour l'édition | Le premier tient la cadence, le second donne focus clavier et accessibilité | Deux techniques de dessin |
| L'interface tire les trames | Aucun rapport par rapport vers JavaScript, pas de file d'attente | L'affichage montre le dernier état |
| Services en ligne de WebView2 coupés | Une connexion vers Microsoft a été constatée puis supprimée | Options non garanties par Microsoft d'une version à l'autre |
| Affichage suspendu fenêtre réduite, environ 30 images/s au repos ou derrière un jeu, 10 pour la 3D derrière un jeu | WebView2 dessinait encore, plus d'un cœur logique occupé | Premier mouvement affiché avec une cinquantaine de ms de retard au plus ; le moteur n'est pas concerné |
| Fil de lecture à la plus haute priorité de la classe normale, sans économie d'énergie | Processeur saturé, une priorité moindre laissait des trous de 50 ms ([mesures](mesures.md)) | Sur un PC trop lent pour la cadence choisie, il doit céder la place de lui-même |
| 1 000 Hz par défaut | Bon rapport coût et finesse ; 2 000 possible | Sous les 8 000 Hz annoncés |
| Chaîne GNU possible pour développer | Fonctionne sans installation système ; les versions publiées utilisent MSVC | `WebView2Loader.dll` à livrer à côté |
| Trois avertissements Svelte filtrés | Syntaxes dépréciées mais prises en charge par la version verrouillée | À migrer lors d'une montée de version |
| Aimant d'angle distinct de la croix | Même aide au centre et en butée, sans zone morte ajoutée | Directions proches de l'axe comprimées |
| Carte de réponse calculée par le vrai moteur | L'aperçu ne peut pas diverger de la sortie | 103 041 calculs à chaque réglage, hors du fil de lecture |
| Modèle 3D construit à partir de photos | Aucun scan public trouvé | Face relevée au demi-millimètre environ sur la photo officielle ; épaisseurs et arrondis estimés |
| three.js, chargé à la demande | Bibliothèque libre et entretenue | 0,65 Mo de code en plus, chargé seulement en 3D |
| Pas de numéro de série ni de marques d'homologation sur le modèle | Identifiant unique, et marques sans objet ici | Étiquette arrière simplifiée |
| Aucun avantage revendiqué pour les profils | Rien n'a été mesuré en jeu | L'utilisateur juge |
| Données toujours dans `%LOCALAPPDATA%\VECTOR`, programme ailleurs | Une mise à jour ou une désinstallation ne peut pas toucher aux profils | Plus de version portable |
| Installateur NSIS de Tauri, par utilisateur | Outil natif du projet, aucun droit administrateur | Un modèle à resynchroniser quand Tauri évolue |
| Sortie refusée si son emplacement est inconnu | VECTOR pourrait relire sa propre sortie et bloquer un bouton | La sortie ne démarre pas sur certains PC |
| Sortie coupée après une veille | Windows peut réattribuer les emplacements | Un clic de plus au réveil |
| M1 à M6 dessinés mais immobiles en 3D | XInput ne les distingue pas | Aucun faux mouvement |
| Mise à jour dans l'application, sans module externe | WinHTTP et l'empreinte de Windows suffisent ; une signature maison garderait sa clé sur le même compte GitHub | Ne protège pas d'un compte GitHub piraté |
| Exécutable non signé | Aucun certificat disponible | Avertissement SmartScreen |
