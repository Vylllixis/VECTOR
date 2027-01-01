// Notes de version : la section de CHANGELOG.md, puis l'installation. Usage : node tools/notes.mjs x.y.z <empreinte>
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const [version, sum] = process.argv.slice(2);
const log = readFileSync(join(dirname(fileURLToPath(import.meta.url)), '..', 'CHANGELOG.md'), 'utf8').replace(/\r/g, '');
const start = log.indexOf(`## [${version}]`);
if (start < 0) throw new Error(`CHANGELOG.md n'a pas de section ${version}`);
const body = log.slice(log.indexOf('\n', start) + 1).split(/\n(?=## \[|\[[^\]]+\]: )/)[0].trim();
if (!body) throw new Error(`La section ${version} est vide`);
console.log(`${body}

## Installer

1. Téléchargez **VECTOR-Setup-${version}.exe** ci-dessous et ouvrez-le. Aucun droit administrateur n'est demandé.
2. Windows peut afficher « Windows a protégé votre ordinateur », car VECTOR n'est pas signé. Vérifiez que le fichier vient bien de cette page, puis choisissez **Informations complémentaires** et **Exécuter quand même**.
3. Branchez la manette et lancez VECTOR depuis le bureau.

Une version déjà installée est remplacée ; vos profils sont conservés.

Empreinte SHA-256 : \`${sum}\``);
