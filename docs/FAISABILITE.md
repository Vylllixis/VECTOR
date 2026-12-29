# VECTOR : étude de faisabilité

Recherche documentaire. Toutes les sources ont été consultées le **29 décembre 2026**, sauf mention contraire. Aucun pilote n'a été installé. Seuls les passages marqués **[T]** viennent d'un essai sur le PC de développement.

**Légende**
- **[T]** testé sur ce PC avec la Wolverine branchée, au repos
- **[C]** confirmé par une source citée
- **[D]** déduit, à vérifier sur la machine
- **[NT]** non trouvé
- **[X]** extrait de moteur de recherche seulement : la page officielle a refusé la lecture automatisée (HTTP 403), à relire dans un navigateur

## 1. Synthèse

| Sujet | Conclusion | Statut |
|---|---|---|
| Lecture | Possible sans pilote : XInput en base, GameInput en complément | [C] API, [D] cadence réelle |
| Sortie sans pilote | Aucune voie démontrée vers un jeu XInput | [NT] |
| Sortie avec pilote | Possible. Chaque solution a un défaut sérieux (section 2) | [C] |
| Masquage de la vraie manette | Point le plus fragile : HidHide a un défaut connu avec les manettes XInput | [C] défaut, [D] effet ici |
| Rocket League en ligne | EAC requis. Aucune position officielle trouvée sur les manettes virtuelles | [X] / [NT] |
| Rocket League hors ligne | Lancement sans EAC prévu par l'éditeur | [X] |

**Recommandation**
1. Livrer d'abord VECTOR **sans sortie virtuelle** : lecture, visualisation, calcul et comparaison de courbes, report manuel des réglages dans Synapse et dans le jeu.
2. Placer la sortie derrière une interface interchangeable, désactivée par défaut et marquée expérimentale.
3. Premier moteur à essayer : **ViGEmBus 1.22.0**, déjà installé par l'utilisateur, jamais installé en silence.
4. Second moteur : **VIIPER + usbip-win2**, après une version d'usbip-win2 contenant le correctif du plantage n° 209.
5. Ne pas présenter la sortie comme autorisée ou sûre en ligne.

### Essais réalisés le 29 décembre 2026

- **[T]** La Wolverine V4 Pro (USB `1532:0A74`) est servie par le pilote Microsoft `xusb22` et lue par XInput à l'emplacement 1, avec Synapse 4 installé.
- **[T]** Elle expose aussi un clavier, une souris et une interface propre à Razer.
- **[T]** Stick immobile, le compteur XInput n'avance pas. La cadence réelle reste à mesurer, stick en mouvement.
- **[T]** InputInjector accepte l'injection sans erreur depuis un programme classique, mais l'état n'apparaît ni dans XInput ni dans Windows.Gaming.Input. Voie écartée.
- **[T]** ViGEmBus et HidHide absents. La sortie n'a donc pas été essayée avec un pilote.

## 2. Sortie virtuelle

### 2.1 Comparatif

| Solution | Dernière version | État | Licence | XInput visible |
|---|---|---|---|---|
| [ViGEmBus](https://github.com/nefarius/ViGEmBus) | 1.22.0, 02/11/2023 | Archivé, retiré | BSD-3 | Oui, Xbox 360 [C] |
| [usbip-win2](https://github.com/vadimgrn/usbip-win2) | 0.9.8.1, 27/09/2026 | Actif | BSD-2 | Transport seul, il faut un émulateur |
| [VIIPER](https://github.com/Alia5/VIIPER) | 0.10.3, 25/12/2026 | Actif | GPL-3, clients MIT | Oui, Xbox 360 [C] |
| [HIDMaestro](https://github.com/hifihedgehog/HIDMaestro) | 2.4.5, 29/12/2026 | Très actif, créé en avril 2026 | MIT | Oui, Xbox 360 et One/Series [C] |
| [libvirtualhid](https://github.com/LizardByte/libvirtualhid) | v2026.914 (stable), 14/09/2026 | Actif, créé en juin 2026 | MIT, pilote « source-available » **payant** | Oui, Xbox 360 [C] |
| [WinUHid](https://github.com/cgutman/WinUHid) | [NT] | Peu actif | MIT | Descripteur à écrire, XInput [NT] |
| [vJoy, fork Brunner](https://github.com/BrunnerInnovation/vJoy) | 2.2.2.0, 19/12/2023 | Dormant | MIT | Non : joystick HID/DirectInput [D] |
| [Nefarius VirtualPad](https://docs.nefarius.at/projects/VirtualPad/) | Non publiée | Actif [D] | Commercial, partenaires seulement [C] | [NT] |
| [Microsoft VHF](https://learn.microsoft.com/en-us/windows-hardware/drivers/hid/virtual-hid-framework--vhf-) | Intégré à Windows | Actif | - | Non directement : HID [D] |

Dates et licences : API GitHub des dépôts liés.

| Solution | Signature | Privilèges | API cliente | Retrait |
|---|---|---|---|---|
| ViGEmBus | « production-signed » [C] | Admin à l'installation [D] | C ([ViGEmClient](https://github.com/nefarius/ViGEmClient), retiré) ; crate `vigem-client` 0.1.4 (2022) | Applications installées [C] |
| usbip-win2 | WHLK ou attestation Microsoft [C] | Admin à l'installation | `usbip.exe` | Applications installées, procédure manuelle fournie [C] |
| VIIPER | Celle d'usbip-win2 | Admin pour USBIP ; serveur en espace utilisateur [C] | TCP ; crate `viiper-client` 0.10.3 (MIT) | Applications installées [C] |
| HIDMaestro | **Certificat créé sur le PC et ajouté aux racines de confiance** [C] | **Admin à chaque création de manette** [C] | .NET 10 | Outil dédié avec aperçu [C] |
| libvirtualhid | MSI « production-signed » [C] | Admin à l'installation, pas ensuite [C] | C++ | MSI |
| VHF | Pilote noyau à écrire et à faire signer | - | Noyau seulement [C] | - |

### 2.2 ViGEmBus

- [C] La 1.22.0 retire l'outil de mise à jour ; le pilote est **inchangé** par rapport à la version précédente. Source : [notes de version](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0).
- [C] Le retrait vient d'un conflit de marque. Le domaine `vigem.org` n'est plus contrôlé par l'auteur depuis fin décembre 2023 : ne jamais y renvoyer. Source : [fin de vie](https://docs.nefarius.at/projects/ViGEm/End-of-Life/).
- [C] Encore utilisé en 2026, par exemple par Nebula (section 6).
- [C] Meilleure latence du banc publié par VIIPER : médiane 12 µs, contre 40 µs pour VIIPER et 32 µs pour HIDMaestro. La mesure porte sur des manettes PlayStation, par un concurrent. Source : [banc E2E](https://github.com/Alia5/VIIPER/blob/main/_testing/e2e/README.md).
- Risque : plus aucun correctif, ni de sécurité ni de compatibilité avec un futur Windows.

### 2.3 usbip-win2 et VIIPER

- [C] La 0.9.8.1 a un **défaut confirmé par l'auteur** pouvant provoquer un écran bleu (0x4E). Le correctif était sur la branche de développement le 06/12/2026, sans version publiée. Les cas signalés concernent des adaptateurs Bluetooth, pas des manettes. Contournement : mode de réception `low-latency`. Source : [ticket 209](https://github.com/vadimgrn/usbip-win2/issues/209).
- [C] L'auteur avertit d'un risque de régressions dans cette version et conseille un point de restauration.
- [C] L'installation redémarre tous les concentrateurs USB 3.0 : les périphériques USB se coupent un instant.
- [C] VIIPER émule une Xbox 360 avec sticks 16 bits et gâchettes 8 bits. Source : [doc Xbox 360](https://github.com/Alia5/VIIPER/blob/main/docs/devices/xbox360.md).
- [C] Une Xbox 360 sur ce transport est prise en charge par `xusb22`, comme une vraie. Source : [HIDMaestro](https://hidmaestro.org/docs/start/platform-support/).
- [C] Le serveur écoute par défaut sur `:3241` et `:3242`, sans adresse. [D] Donc sur toutes les interfaces réseau : le lancer avec `--usb.addr=127.0.0.1:3241 --api.addr=127.0.0.1:3242`. Source : [options](https://github.com/Alia5/VIIPER/blob/main/docs/cli/server.md).
- [C] libVIIPER impose la GPL-3 à l'application ; le serveur séparé, non.
- [NT] Possibilité de choisir le mode `low-latency` lorsque VIIPER attache la manette lui-même.

### 2.4 HIDMaestro

- [C] Pilote principal en mode utilisateur (UMDF2) : un bogue ne plante pas Windows.
- [C] `InstallDriver()` crée un certificat valable dix ans, dans les magasins `Root` et `TrustedPublisher` de la machine ; la clé privée reste sur le PC. Source : [installation et signature](https://hidmaestro.org/docs/reference/driver-install-and-signing/).
- [D] C'est un affaiblissement durable de la confiance de la machine : à ne pas imposer dans un éditeur de courbes.
- [C] Un client Rust existe, mais il est archivé depuis le 24/12/2026 et lié aux pilotes 2.0.0. Source : [dépôt](https://github.com/janeblower/hidmaestro-client-rust).
- [C] Le projet dit qu'un anti-triche noyau peut détecter ses manettes et qu'il ne les cache pas.

### 2.5 libvirtualhid

- [C] Techniquement proche du besoin : mode utilisateur, signature de production, applications sans droits administrateur.
- [C] Licence par machine obligatoire, avec validation en ligne. Source : [pilote Windows](https://github.com/LizardByte/libvirtualhid/blob/master/docs/windows-driver.md).
- [C] Le projet rappelle que Microsoft n'offre **aucune API publique de pilote XInput virtuel** ; le contrat XUSB utilisé n'est pas documenté.

### 2.6 API WinRT InputInjector

- [C] `InitializeGamepadInjection` et `InjectGamepadInput` existent depuis Windows 10 1709.
- [C] La capacité restreinte `inputInjectionBrokered` doit être déclarée dans un manifeste de paquet. Source : [InputInjector](https://learn.microsoft.com/en-us/uwp/api/windows.ui.input.preview.injection.inputinjector).
- [C] L'accord du Store n'est pas requis pour une application installée hors Store. Source : [capacités](https://learn.microsoft.com/en-us/windows/uwp/packaging/app-capability-declarations).
- [D] Un exe Win32 non empaqueté n'a pas ce manifeste, donc n'est pas un cas pris en charge.
- **[T]** Injection acceptée, mais invisible pour XInput et Windows.Gaming.Input : inutilisable pour un jeu.

### 2.7 GameInput 4.1 : IGameInputAutomation

- [C] La version 4.1 ajoute une interface d'injection de manette synthétique « pour tests automatisés ». Source : [NuGet](https://www.nuget.org/packages/Microsoft.GameInput).
- [NT] Portée vers d'autres processus, visibilité XInput, documentation de référence. À lire dans l'en-tête du paquet. Usage de test, pas de sortie de jeu.

### 2.8 Masquage de la manette physique : HidHide

- [C] Version 1.5.230 du 11/05/2024, licence MIT, pilote filtre noyau. Code encore modifié en novembre 2026, sans nouvelle version. Source : [dépôt](https://github.com/nefarius/HidHide).
- [C] Redémarrage possible à l'installation et au retrait. Source : README du dépôt.
- [C] La documentation cite Rocket League : avec deux manettes visibles, le jeu peut passer en mode deux joueurs. Source : [guide](https://docs.nefarius.at/projects/HidHide/Simple-Setup-Guide/).
- [C] Le blocage des manettes XInput est signalé comme peu fiable. Un utilisateur l'a constaté **avec une Xbox 360 dans Rocket League** ; la ligne de commande est donnée comme contournement. Ces échanges datent de 2021. Source : [ticket 39](https://github.com/nefarius/HidHide/issues/39).
- [C] L'accès au pilote sous-jacent n'est bloqué que si l'appareil n'expose que des interfaces HID, toutes sélectionnées. Source : README.
- [D] La Wolverine expose une interface `xusb22` en plus de ses interfaces HID : le masquage peut donc échouer. **C'est le premier essai à faire avant tout développement de la sortie.**
- [D] Masquer toutes ses interfaces peut aussi gêner Synapse, à placer en liste d'autorisation.

### 2.9 Isolation du noyau et liste de blocage

- [C] La liste de pilotes vulnérables est active par défaut depuis Windows 11 2022, et imposée quand l'intégrité de la mémoire (HVCI), Smart App Control ou le mode S est actif. Source : [Microsoft](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/design/microsoft-recommended-driver-block-rules).
- [C] La liste téléchargeable (10.0.29545.0) ne contient aucune règle **nommée** ViGEm, HidHide, usbip ou vJoy. Une règle par simple empreinte, sans nom lisible, échapperait à cette recherche.
- [C] usbip-win2 0.9.8.1 est signalé en fonctionnement avec VBS/HVCI actif (ticket 209, avec le plantage décrit).
- [NT] Déclaration officielle de compatibilité HVCI pour ViGEmBus 1.22.0 ou HidHide 1.5.230.
- VECTOR ne doit jamais demander de désactiver HVCI, Secure Boot ou la liste de blocage.

## 3. Lecture

| API | Arrière-plan | Boutons M1 à M6 | Points utiles |
|---|---|---|---|
| XInput | Oui [D] | Non | Stable, 4 emplacements |
| GameInput v4 | Sur demande [C] | Pas sur le protocole XUSB [C] | Horodatage, historique de 0,5 s |
| Raw Input | `RIDEV_INPUTSINK` [C] | [D] si l'action émise est clavier/souris | Utile pour MI_01 |
| HID direct | Oui [D] | MI_02 non documentée [NT] | Rétro-ingénierie, à éviter |
| SDL3 | Option prévue [C] | Non sur XInput [D] | S'appuie sur XInput ici |

### 3.1 XInput

- [C] Quatre manettes au plus ; l'indice est attribué par XInput et non modifiable. Source : [prise en main](https://learn.microsoft.com/en-us/windows/win32/xinput/getting-started-with-xinput).
- [C] Sticks sur 16 bits signés, gâchettes sur 8 bits. Source : [XINPUT_GAMEPAD](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_gamepad).
- [C] `dwPacketNumber` ne change que si l'état a changé. Source : [XINPUT_STATE](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_state).
- [D] Manette immobile, le compteur ne mesure donc pas la cadence. Il faut un stick en mouvement et compter les changements distincts : c'est une borne basse.
- [C] Le bouton Guide n'est pas exposé par l'API documentée. SDL utilise l'ordinal 100, non documenté. Source : [SDL_xinput.c](https://github.com/libsdl-org/SDL/blob/main/src/core/windows/SDL_xinput.c).
- [NT] Cadence maximale de `xusb22`, et preuve que 8 000 Hz arrivent jusqu'à XInput sur cette manette. **À mesurer, ne pas afficher 8 000 Hz comme acquis.**

### 3.2 GameInput

- [C] Version NuGet actuelle : 4.1.327. La redist 4.0 constatée est donc antérieure.
- [C] Par défaut, l'entrée n'arrive qu'à l'application au premier plan. En v4 : `EnableBackgroundInput(true)`. En v3 et avant : `SetFocusPolicy`. Source : [EnableBackgroundInput](https://docs.xbox.com/reference/input/gameinput/interfaces/igameinput/methods/igameinput_enablebackgroundinput).
- [C] Avec une DLL placée à côté de l'exe, l'arrière-plan **est ignoré** : la redist doit être installée. Source : [sideloading](https://docs.xbox.com/build/core-features/common/input/overviews/input-agility-redistributable).
- [C] La v4 supprime les politiques exclusives de premier plan. Source : même page EnableBackgroundInput.
- [D] Un jeu utilisant une version antérieure peut encore en demander une.
- [C] Quatre palettes sont prévues par l'API, mais Microsoft précise que le protocole XInput ne prend pas en charge de boutons supplémentaires. Source : [interfaces matérielles](https://docs.xbox.com/build/core-features/common/input/hardware/input-hardware-interfaces).
- [C] En-tête et bibliothèque statique sous MIT depuis la 3.5 ; le runtime reste sous conditions Microsoft, qui prévoient sa redistribution avec l'application. Source : [licence](https://www.nuget.org/packages/Microsoft.GameInput/4.1.327/License).
- [NT] Cadence garantie, et liaison Rust officielle.

### 3.3 Raw Input, HID et DirectInput

- [C] Par la voie DirectInput, les deux gâchettes sont fusionnées sur un axe. Source : [Microsoft](https://learn.microsoft.com/en-us/windows/win32/xinput/xinput-and-directinput).
- [D] La vue HID d'une manette XInput ne remplace donc pas XInput.

### 3.4 SDL3

- [C] Version stable 3.4.22 (01/12/2026).
- [C] `0x1532/0x0A74` est **absent** de la liste de manettes SDL (branche principale) et du pilote Linux `xpad`, qui connaît les V3 Pro. Sources : [controller_list.h](https://github.com/libsdl-org/SDL/blob/main/src/joystick/controller_list.h), [xpad.c](https://github.com/torvalds/linux/blob/master/drivers/input/joystick/xpad.c).
- [D] Elle devrait fonctionner comme manette XInput générique, sans boutons M1 à M6. SDL n'apporte pas assez pour justifier la dépendance.

### 3.5 API Razer

- [C] Le [portail développeur](https://developer.razer.com/) présente éclairage, haptique, audio et services.
- [NT] Aucune API publique pour lire ou écrire deadzones, profils ou cadence d'une manette. Report manuel dans Synapse ; ne pas modifier ses fichiers ni envoyer de commandes à MI_02.

## 4. Razer Wolverine V4 Pro

Sources : [guide officiel PDF](https://dl.razerzone.com/master-guides/RazerSynapse4/WOLVERINEV4PRO-00002676-en.pdf), [page produit](https://www.razer.com/console-controllers/razer-wolverine-v4-pro), [fil Razer Insider](https://insider.razer.com/console-peripherals-11/razer-wolverine-v4-pro-for-the-pro-92064), [test PC Gamer](https://www.pcgamer.com/hardware/controllers/razer-wolverine-v4-pro-review/).

| Point | Valeur | Statut |
|---|---|---|
| Cadence PC | « Jusqu'à 8 000 Hz » | [C] page produit |
| Détail par liaison | 8 000 Hz sur PC en filaire **et** en 2,4 GHz ; 250 Hz sur Xbox | [C] fiche du fil Insider |
| Réglage de cadence | Oui, dans Synapse ; valeurs non listées dans le guide | [C] / [NT] |
| Liaisons | USB-C et 2,4 GHz par dongle | [C] |
| Bluetooth | Mentionné nulle part, donc probablement absent | [D] |
| Sticks | Capacitifs haute résolution, disposition asymétrique | [C] |
| Boutons arrière | 4 amovibles : M3 à M6 | [C] guide |
| Boutons supérieurs supplémentaires | 2 « claw grip » : M1 et M2, entre gâchettes (LT/RT) et bumpers (LB/RB) | [C] |
| Gâchettes | Course 0 à 8,2 mm ou 0 à 1,3 mm, par deux interrupteurs physiques | [C] |
| Profils embarqués | 4 | [C] |
| Modes | Xbox (blanc), XInput PC (vert), HID PC (violet) | [C] |

- [C] La manette donne la priorité au câble au démarrage.
- [C] M1 à M6 sont **sans affectation par défaut**. Ils peuvent copier un bouton ou émettre clavier ou multimédia.
- Un message d'utilisateur numérote ces boutons à l'inverse (M1 à M4 à l'arrière) : suivre le guide officiel.
- [C] Synapse documente : cadence, mode, deadzone gauche et droite, circularité, prévention de double deadzone, clutch de sensibilité, actionnement des gâchettes, Rapid Trigger, SOCD, calibration.
- [NT] **Aucun éditeur de courbe de réponse des sticks n'est décrit dans le guide.** C'est l'espace fonctionnel de VECTOR. À vérifier dans Synapse 4 : le guide se dit incomplet.
- [C] Razer indique 0 % de deadzone sans filtrage : de petits mouvements visibles au repos sont normaux, pas une dérive.
- [NT] Page de support dédiée sur mysupport.razer.com. [X] Un programme de mise à jour V4 Pro v1.02.00_r1 y figure ([index](https://mysupport.razer.com/app/answers/detail/a_id/4166/)).
- [NT] Condition précise pour obtenir 8 000 Hz (port, mode, micrologiciel), et mesure indépendante.

## 5. Rocket League, Epic et EAC

### 5.1 Avec ou sans EAC

- [X] Depuis le **28 avril 2026**, EAC est requis sur PC pour les matchs en ligne, matchs privés et tournois. Source : [annonce](https://www.rocketleague.com/news/easy-anti-cheat-comes-to-rocket-league-on-pc-today).
- [X] Sans EAC restent disponibles : entraînement, jeu hors ligne, LAN et replays, avec les mods.
- [X] Steam propose le choix à chaque lancement. Chez Epic, l'option de lancement `-noeac` désactive EAC et doit être retirée à la main ensuite. Source : [aide Epic](https://www.epicgames.com/help/c-37599050/c-42869540/how-to-enable-easy-anti-cheat-for-rocket-league-a16737879).
- [X] EAC doit rester installé. Source : [aide Epic](https://www.epicgames.com/help/c-37599050/c-Trending_0/how-do-i-install-easy-anti-cheat-on-my-computer-to-play-rocket-league-a18535670).
- [NT] Fonctionnement sans aucune connexion Internet.

### 5.2 Règles

- [C] Les conditions d'Epic (20/10/2025) interdisent les triches « logiciels, outils et matériel », y compris **présents sur la machine ou connectés**. Elles visent ce qui donne un avantage injuste : bots, hacks, add-ons, scripts ou mods non approuvés. Source : [CGU](https://cdn1.epicgames.com/eulatracking-download/preview_epicgames_tos/en/v1/r11/824fe3fee93a31b426bf1daf4921295c.pdf).
- [C] Epic ne révèle pas ce que ses outils détectent, et peut sanctionner sans préavis. Un appel est possible. Source : mêmes CGU.
- [C] Les règles communautaires demandent de jouer loyalement et ne parlent pas de manettes dans la section consultée. Source : [règles](https://cdn1.epicgames.com/eulatracking-download/community-rules/en/v1/r2/226531d23b109bd53cafcd6e2a82143a.pdf).

| Outil | Position officielle Epic/Psyonix pour Rocket League |
|---|---|
| Steam Input | [NT] |
| DS4Windows, ViGEmBus, HidHide | [NT] |
| reWASD | [NT] ; un [fil du forum reWASD](https://forum.rewasd.com/forum/rewasd/technical-questions-aa/224809-can-t-use-rewasd-in-rocket-league-at-all) signale une seconde manette détectée, sans solution [X] |
| Courbe appliquée par un logiciel tiers | [NT] |

- [X] EA bloque volontairement DS4Windows et reWASD dans certains de ses jeux. C'est un autre anti-triche : un précédent, pas une preuve pour Rocket League.

**Ce qui reste incertain** : la tolérance d'EAC, le statut d'une courbe non linéaire, et le risque lié à la simple présence des pilotes. Poser la question par écrit au support Epic avant tout usage en ligne.

**Règles pour VECTOR** : sortie désactivée par défaut ; pas de macro, turbo ni automatisation ; aucune lecture mémoire ou injection dans le jeu ; aucune dissimulation face à EAC ; avertissement clair avant activation.

## 6. Nebula Controller Mapper (référence seulement)

Sources : [FAQ](https://nebulamapper.com/faq) et [sécurité](https://nebulamapper.com/safety), version 0.9.0 en accès anticipé. Déclarations de l'éditeur, non vérifiées.

- Boutons, sticks et gâchettes vers clavier, souris, ou manette virtuelle Xbox 360 / DualShock 4.
- Lecture par XInput pour les manettes Xbox, SDL 3 pour les autres.
- Sortie par ViGEmBus ; masquage par HidHide, réservé à l'offre Pro.
- Lecture 1 000 fois par seconde ; latence médiane annoncée de 1,0 ms.
- Gratuit : remappage, combinaisons, manette virtuelle, profils illimités, bascule par jeu. Pro (7,99 $/mois ou 59,99 $/an) : gyroscope, couches, macros, menus radiaux, viseur, clavier-souris, masquage.
- Profils JSON locaux avec export ; ni service ni télémétrie annoncés.
- L'éditeur ne garantit aucun jeu et classe EAC parmi les cas à vérifier avant de jouer.
- [NT] Courbes de réponse : non décrites dans la FAQ. Razer n'y est pas cité.

À retenir : mêmes briques que VECTOR, et une page de sécurité franche. Ne pas copier l'interface, les textes ni les ressources.

## 7. Essais à faire avant de développer la sortie

| Ordre | Essai | Critère de décision |
|---|---|---|
| 1 | Compter les changements XInput, stick en rotation, à chaque cadence Synapse | Cadence réelle connue |
| 2 | Même mesure avec GameInput en arrière-plan | GameInput retenu ou non |
| 3 | Vérifier la présence d'une courbe de réponse dans Synapse 4 | Utilité de la sortie confirmée ou non |
| 4 | Avec accord de l'utilisateur et point de restauration : HidHide, manette masquée, Rocket League sans EAC | **Si la vraie manette reste visible, abandonner la sortie** |
| 5 | ViGEmBus hors ligne : une seule manette vue, arrêt propre, mise au neutre | Moteur expérimental accepté |
| 6 | Désinstallation complète et contrôle de l'état initial | Réversibilité prouvée |

Les étapes 4 à 6 installent des pilotes noyau : elles exigent un accord explicite de l'utilisateur.
