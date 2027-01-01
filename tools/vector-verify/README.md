# vector-verify

Outil console en lecture seule qui contrôle de l'extérieur ce que VECTOR produit. Il ne partage
aucun code avec l'application : il lit XInput et Raw Input, comme le ferait un jeu.

## Utiliser

Installé avec VECTOR : ouvrez **Terminal**, puis

```powershell
cd $env:LOCALAPPDATA\Programs\VECTOR
.\vector-verify --aide
```

## Construire

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
target\release\vector-verify.exe --aide
```

Codes de sortie : 0 conforme ou terminé, 1 échec ou manette absente, 2 double entrée probable,
3 non concluant, 64 arguments invalides, 130 interrompu.

## Procédure

Les exemples supposent la manette physique à l'emplacement 0 et la sortie virtuelle au 1.
Windows peut les attribuer autrement : `liste` avant et après l'activation, puis `lire` sur chaque
emplacement, permettent de les reconnaître.

### 1. État initial, sortie VECTOR arrêtée

```
.\vector-verify liste
.\vector-verify lire --slot 0
.\vector-verify cadence --slot 0
```

Attendu : un seul emplacement occupé et pas de `VID_045E&PID_028E`, sauf si une vraie manette
Xbox 360 est branchée. Noter le résultat de `liste`, il sert de référence à l'étape 4.

### 2. Sortie VECTOR active

Pousser le stick gauche en diagonale haut-droite et le tenir. Contrôler d'abord l'entrée, puis la
sortie sans relâcher (ou dans deux consoles) :

```
.\vector-verify attendu --slot 0 --lx 0.707 --ly 0.707 --tol 0.05
.\vector-verify attendu --slot 1 --lx 1 --ly 1 --tol 0.05
.\vector-verify comparer --entree 0 --sortie 1 --duree 20 --csv mesure.csv
```

Sortie attendue pour une entrée (0,707 ; 0,707), avec le profil Rocket League :

| Réglage   | Sortie          |
|-----------|-----------------|
| Square    | (1 ; 1)         |
| Hybrid 50 | (0,854 ; 0,854) |
| Circular  | (0,707 ; 0,707) |
| Native    | identique à l'entrée, quelle qu'elle soit |

Si l'entrée réelle s'écarte de (0,707 ; 0,707), la sortie s'écarte aussi : ne conclure que si le
premier contrôle est conforme. Pour `comparer`, tenir plusieurs positions : la sortie suit l'entrée
avec un retard non mesuré, et le bilan ne retient que les positions tenues 50 ms.

### 3. Double entrée

```
.\vector-verify double --duree 10
```

Faire tourner les sticks de la seule manette physique. Le code 2 signale deux emplacements qui
bougent ensemble. C'est normal quand VECTOR émet ; il reste alors à s'assurer que le jeu n'en lit
qu'un. L'outil ne sait pas ce que le jeu lit.

### 4. Restauration après arrêt

Arrêter la sortie dans VECTOR, puis :

```
.\vector-verify liste
.\vector-verify attendu --slot 0 --lx 0 --ly 0 --tol 0.1
.\vector-verify attendu --slot 1 --lx 0 --ly 0
```

Attendu : même `liste` qu'à l'étape 1, manette physique toujours lisible (sticks relâchés), et
échec du dernier contrôle avec « aucune manette à l'emplacement XInput 1 ».

## Limites

- XInput public ne relie pas un emplacement à un VID/PID.
- `comparer` signale les boutons et gâchettes différents : c'est normal si le profil les remappe.
- `double` compare le même axe des deux côtés et ignore les boutons. Deux manettes tenues par deux
  personnes peuvent, sur une courte durée, bouger de façon semblable. Un emplacement qui apparaît
  pendant la mesure n'est pas suivi.
- `cadence` mesure des lectures, des paquets et des messages, jamais une latence physique. Un stick
  immobile peut ne produire aucun nouveau paquet.
- Le CSV contient uniquement des temps relatifs, des numéros de paquet et des positions.
