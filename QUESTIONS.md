# Questions différées et réponses retenues

| Question | Réponse retenue | Justification | Effet sur le projet | À vérifier au retour |
|---|---|---|---|---|
| Où livrer le ZIP ? | Dans `dist/`, à la racine de VECTOR | Aucune publication demandée | Archive privée locale | Rien |
| Rust, Node et MSVC sont absents. Faut-il les installer dans Windows ? | Non : chaîne portable dans `.tools/` (Rust GNU, Node, w64devkit), empreintes SHA-256 vérifiées | Aucune installation système autorisée | Compilation sans MSVC ni droits administrateur | Supprimer `.tools/` quand il ne sert plus |
| Une Wolverine V4 Pro est branchée sur ce PC. Peut-on l’utiliser ? | Oui, en lecture seule, sans déclencher de vibration | Le cahier des charges demande une lecture réelle | Lecture réelle vérifiée, mais personne ne manipule les sticks | Essais physiques de `TEST_REPORT.md` |
| Le PC utilisé n’est pas le PC principal décrit (i7-13650HX, RTX 5070 Laptop). | Mesures publiées avec le matériel réel | Aucun résultat inventé | Performances valables pour ce portable | Refaire les mesures sur l’i5-13400F |
| Quel pilote de sortie virtuelle retenir ? | ViGEmBus 1.22.0, derrière une interface remplaçable, désactivé par défaut | Seul pilote signé et libre exposant une manette XInput sans service réseau ; archivé en 2023, donc sans correctif | Sortie codée et testée avec une doublure | Décider si ce risque est acceptable |
| ViGEmBus est absent. Faut-il l’installer ? | Non, action reportée | Pilote noyau, droits administrateur | Sortie effective non vérifiée sur matériel | Installation manuelle puis essais |
| La sortie est-elle autorisée en ligne dans Rocket League ? | Considérée comme non établie | Aucune position officielle trouvée, pages officielles inaccessibles aux outils (403) | Recommandation limitée aux essais indépendants et hors ligne | Relire les pages officielles, contacter le support |
| Peut-on obtenir une sortie sans pilote ? | Non : InputInjector essayé, invisible pour XInput et Windows.Gaming.Input | Résultat d’essai sur ce PC | ViGEmBus reste nécessaire pour un jeu | Rien |
| WebView2 se connecte à Microsoft quand la fenêtre est réduite. Que faire ? | Couper ce service pour VECTOR seulement, par ses options de lancement | L’application doit fonctionner sans réseau | Aucune connexion distante observée ensuite | Refaire la mesure après une mise à jour de WebView2 |
| Que faire si l’emplacement de la manette virtuelle reste inconnu ? | Refuser la sortie | VECTOR pourrait relire sa propre sortie et bloquer un bouton | Message clair, sortie inactive | Essai C2 de `TEST_REPORT.md` |
| Faut-il couper la sortie après une veille ? | Oui, réactivation manuelle | Windows peut réattribuer les emplacements | Un clic de plus au réveil | Essai A7 |
| Faut-il signer `VECTOR.exe` ? | Non, action reportée | Aucun certificat disponible | SmartScreen peut avertir au premier lancement | Décider si l’archive est transmise à des amis |
| Windows bloque les scripts PowerShell par défaut. Faut-il changer ce réglage ? | Non, commandes manuelles équivalentes dans `README.md` | Aucune protection contournée | Les scripts demandent un choix de l’utilisateur | Rien |
| Existe-t-il un scan de la Wolverine V4 Pro ? | Aucun trouvé : modèle refait d'après photos | Fidélité demandée, sans copier de fichier propriétaire | Face fidèle, épaisseurs estimées | Comparer à votre manette et signaler les écarts |
| Que montrer de M1 à M6 en 3D ? | Pièces présentes, immobiles | XInput ne les distingue pas | Aucun faux mouvement | Rien |
| Peut-on écrire une licence publique ? | Non : tous droits réservés | Projet privé | Redistribution à décider par l’utilisateur | Choisir une licence en cas de partage |
