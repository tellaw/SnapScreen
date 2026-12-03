# SnapScreen

Capture d'écran et annotation pour macOS et Windows. État : **prototypes** (phase 0).
Voir [specs/](specs/README.md) et les [résultats des prototypes](specs/08-resultats-prototypes.md).

## Développement

Prérequis : Rust (rustup), Node.js, et sur macOS Xcode.

```sh
npm install
npm run tauri dev                      # lance l'application
npm run tauri build -- --bundles app   # SnapScreen.app
npm run check                          # vérification des types
npm test                               # tests du modèle de l'éditeur
```

L'application vit dans la barre des menus, sans icône dans le Dock : c'est ce qui
permet à la bibliothèque et aux éditeurs de s'ouvrir sur l'espace qu'on regarde,
même celui d'une application en plein écran. Une fenêtre passée derrière une autre
se rappelle par le menu « Bibliothèque… ». `Ctrl+Maj+1` capture une zone,
`Ctrl+Maj+2` une fenêtre (surlignée au survol) : une barre apparaît en haut de
l'écran de sélection pour changer de mode, régler le retardateur (3, 5 ou 10 s)
et les actions après capture (éditeur, copie). Les réglages valent pour la
capture en cours ; avec un délai, on choisit d'abord, puis l'écran est repris à
la fin du décompte. `Ctrl+Maj+3` capture l'écran sous le pointeur, sans barre.
Les images sont enregistrées dans `~/Pictures/SnapScreen`. On capture ce qui est à
l'écran : la bibliothèque et les éditeurs ouverts restent en place (et peuvent être
capturés), et l'espace de travail ne change pas. Seul « Nouvelle capture… » écarte
la bibliothèque le temps du choix.
Le menu « Bibliothèque… » affiche les captures de ce dossier : ouvrir, afficher
dans le dossier, mettre à la corbeille. On peut y nommer une capture, la décrire,
l'étiqueter (« Détails… »), la mettre en favori, chercher (`⌘F`) par nom, description,
étiquette, application, type ou date, et filtrer. Le
type et l'application ne sont connus que pour les captures récentes.
La colonne de gauche range les captures en **dossiers et sous-dossiers** : « + Dossier »,
« + Sous-dossier », renommer, supprimer (le contenu remonte d'un niveau). On range
une capture en la glissant sur un dossier ou avec la liste sous sa vignette ; un
dossier se glisse dans un autre. Ce sont des classements : sur le disque, les images
restent toutes dans `~/Pictures/SnapScreen`.
**Importer des images…**, ou les déposer sur la fenêtre, ajoute à la bibliothèque
des PNG, JPEG, WebP, GIF (première image), BMP ou TIFF, copiés en PNG dans le
dossier affiché ; les originaux ne sont pas touchés.
« Copier » copie en un clic l'image avec ses annotations ; « ↓ PNG », « ↓ JPG »
et « ↓ WebP » (sans perte) l'enregistrent dans le dossier Téléchargements, sans
écraser de fichier. Ces boutons sont aussi dans l'éditeur (`⌘S` : PNG).

L'éditeur s'ouvre après chaque capture, ou depuis la bibliothèque. La capture
d'origine n'est pas modifiée : les annotations sont gardées dans le dossier de
données de l'application. « Dupliquer » ajoute à la bibliothèque une copie aplatie.
Quel que soit l'outil, survoler un objet montre ses poignées et permet de le
déplacer ou de le déformer ; `Alt` permet de tracer par-dessus.

À gauche, le rail d'outils : sélection (`V`), **formes et bulles** (`F` : formes,
cadres et bulles de texte, flèches et lignes, repères), texte (`T`), numéro (`S`),
tampons (`M`), crayon (`P`), surligneur (`H`), spotlight (`G`), flou (`B`),
loupe (`Z`), recadrage (`C`). À droite, l'inspecteur règle l'objet sélectionné ou
l'outil : style, couleurs, police, contour, coins, ombre portée, calques. Autour
d'un texte, « Cadre autour du texte » pose un encadré, un carré, un rond, une
bulle, une étiquette, une note… ou le retire ; choisi avant de taper, le cadre
s'ajuste à la saisie.

Variables du prototype : `SNAPSCREEN_OVERLAY=ondemand` (fenêtre de sélection créée
à la demande), `SNAPSCREEN_BENCH=<essais>` (utilisée par `bench/measure.py`).

## Release

- **Local** : `npm run release` incrémente la version (`0.1.3` → `0.1.4`, dans
  `tauri.conf.json`, `package.json` et `Cargo.toml`) puis construit
  `src-tauri/target/release/bundle/dmg/SnapScreen_<version>_aarch64.dmg`.
- **GitHub** : chaque push sur `main` lance `.github/workflows/release.yml` : tests,
  build universel (Apple Silicon et Intel) et publication du `.dmg` dans les
  Releases, en version `0.1.<numéro du build>`.
- Le numéro s'affiche dans la bibliothèque, bouton **?**.
- L'application est signée « ad hoc », sans compte Apple Developer : au premier
  lancement d'un `.dmg` téléchargé, macOS la bloque. Clic droit › **Ouvrir**, ou
  **Réglages Système › Confidentialité et sécurité › Ouvrir quand même**.
