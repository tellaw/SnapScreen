# SnapScreen

Capture d'écran et annotation. État : en développement, **macOS uniquement** ;
Windows est prévu. Voir [specs/](specs/README.md) et le
[plan des lots](specs/07-plan.md).

## Développement

Prérequis : Rust (rustup), Node.js, et sur macOS Xcode.

```sh
npm install
npm run tauri dev                      # lance l'application
npm run tauri build -- --bundles app   # SnapScreen.app
npm run check                          # vérification des types
npm test                               # tests du modèle de l'éditeur
```

Au premier lancement, une fenêtre d'accueil guide les autorisations ; elle revient
tant que l'enregistrement de l'écran manque. **Réglages…** (barre des menus, ou
`⌘,` depuis la bibliothèque) permet de changer les raccourcis cités ci-dessous, de
lancer SnapScreen à l'ouverture de session et de couper la recherche de mises à
jour. L'application installée n'a qu'une instance : la relancer ouvre la
bibliothèque.

Une seule fenêtre de travail à la fois : ouvrir un éditeur (après une capture ou
depuis la bibliothèque) ferme la bibliothèque, les réglages et l'autre éditeur ;
revenir à la bibliothèque ferme l'éditeur. Les annotations sont déjà enregistrées.

L'application vit dans la barre des menus. Tant qu'une bibliothèque, un éditeur ou
les réglages sont ouverts, elle apparaît aussi dans le **Dock**, dans `⌘Tab` et en
haut de l'écran (menus SnapScreen, Fichier, Édition, Présentation, Image, Outils, Objet, Capture, Fenêtre :
les commandes de l'éditeur et de la bibliothèque, grisées quand elles ne s'appliquent pas). Exception : sur
l'espace d'une application **en plein écran**, elle reste hors du Dock, faute de
quoi macOS ferait changer d'espace. `Ctrl+Maj+1` capture une zone,
`Ctrl+Maj+2` une fenêtre (surlignée au survol) : une barre apparaît en haut de
l'écran de sélection pour changer de mode, régler le retardateur (3, 5 ou 10 s)
et les actions après capture (éditeur, copie). Les réglages valent pour la
capture en cours ; avec un délai, on choisit d'abord, puis l'écran est repris à
la fin du décompte. `Ctrl+Maj+3` (ou **Écran** dans la barre, touche `3`) désigne
un écran : celui que survole le pointeur devient bleu, un clic le capture.

`Ctrl+Maj+4` (ou **Défilement** dans la barre, touche `4`) capture une zone qui
défile, une page web par exemple : on clique sur la fenêtre (survolée, elle
s'éclaire) ou on trace une zone, qui défile seule jusqu'à la fin du contenu ; les
images sont recollées en une seule. Un aperçu flottant, en haut à droite de l'écran, montre l'image qui s'assemble ;
il n'apparaît pas dans la capture. Bouger la souris met le défilement en pause, et
**Terminer la capture**, dans l'aperçu, l'enregistre (sinon, au bout de deux
minutes). Les en-têtes fixes n'apparaissent qu'une fois ; un décor fixe ou une
colonne « collante » ne gêne pas le raccord. Simuler la molette demande l'autorisation **Accessibilité** (Réglages
Système › Confidentialité et sécurité) ; sans elle, seule la zone visible est
capturée.
Les images sont enregistrées dans `~/Pictures/SnapScreen`. On capture ce qui est à
l'écran : la bibliothèque et les éditeurs ouverts restent en place (et peuvent être
capturés), et l'espace de travail ne change pas. Seul « Nouvelle capture… » écarte
la bibliothèque le temps du choix.
La bibliothèque a une barre latérale (vues, dossiers, applications) et un panneau de
détails, repliables ; un clic désigne une capture, un double-clic l'ouvre.
Le menu « Bibliothèque… » affiche les captures de ce dossier : ouvrir, afficher
dans le dossier, mettre à la corbeille. On peut y nommer une capture, la décrire,
l'étiqueter (« Détails… »), la mettre en favori, chercher (`⌘F`) par nom, description,
étiquette, application, type ou date, et filtrer. Le
type et l'application ne sont connus que pour les captures récentes.
`Ctrl+Maj+5` **répète la dernière capture** (même zone, écran, fenêtre ou
défilement). Pendant le tracé d'une zone, une **loupe** suit le pointeur ; les
flèches ajustent d'un pixel, de dix avec `Maj`.
En bas de l'éditeur, les **miniatures** de la bibliothèque (repliables) : un clic
passe de l'une à l'autre dans la même fenêtre, les annotations étant enregistrées.
**Redimensionner** change la taille de l'image : unité au choix (pixels, pourcentage,
centimètres, millimètres, pouces), largeur et hauteur, proportions gardées ou non. Les
annotations suivent et l'original part à la corbeille.

**Texte** (en haut de l'éditeur) lit le texte d'une zone tracée à la souris, ou de toute
l'image : il se corrige puis se copie. La lecture est faite par macOS,
hors ligne.
Dans l'éditeur, `⌘V` colle aussi une image venue d'ailleurs ; **Glisser** (en haut)
dépose l'image annotée dans le Finder ou une messagerie ; **Mes styles**, à droite,
enregistre vos réglages pour les réappliquer d'un clic.
Les images copiées, exportées ou glissées portent un **filigrane SnapScreen** en
bas à droite. La capture enregistrée dans la bibliothèque reste intacte. Le
déblocage par une version payante se branchera dans `src-tauri/src/license.rs`.
Pour le texte et les bulles, le panneau de droite propose des **mises en forme**
toutes prêtes, avec aperçu : liseré blanc épais, en huit couleurs, encadrées ou en
lettres seules. La police, la taille et l'italique choisis sont conservés.
L'outil **Loupe** (`Z`) met un détail en avant : on entoure la partie voulue, sa
copie agrandie se pose à côté, reliée par un trait. La copie se déplace et se
redimensionne (le grossissement suit) ; les deux points sur la zone la déplacent
et changent sa taille.
Dans l'éditeur, un **cadre bleu à poignées** entoure l'image : en tirant une
poignée, la partie retirée est grisée ; **Recadrer** ou `⌘S` l'enlève pour de bon,
`Échap` annule. L'original part à la corbeille et les annotations suivent.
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
à la demande), `SNAPSCREEN_BENCH=<essais>` (utilisée par `bench/measure.py`),
`SNAPSCREEN_SCROLLTEST=x,y,largeur,hauteur` (capture avec défilement de cette zone,
en points, puis sortie ; `SNAPSCREEN_SCROLLOUT=<fichier.png>` pour garder l'image).

## Release

- **Local** : `npm run release` incrémente la version (`0.1.3` → `0.1.4`, dans
  `tauri.conf.json`, `package.json` et `Cargo.toml`) puis construit
  `src-tauri/target/release/bundle/dmg/SnapScreen_<version>_aarch64.dmg`.
- **GitHub** : chaque push sur `main` lance `.github/workflows/release.yml` : tests,
  build universel (Apple Silicon et Intel) et publication du `.dmg` dans les
  Releases, en version `0.1.<numéro du build>`.
- Le numéro s'affiche dans la bibliothèque, bouton **?**.
- **Mises à jour** : au lancement, l'application installée consulte
  `releases/latest/download/latest.json` sur GitHub et propose la nouvelle version ;
  menu de la barre des menus › **Rechercher une mise à jour…** pour vérifier à la
  main. L'archive est signée : la clé privée est dans
  `~/.tauri/snapscreen-updater.key` (à sauvegarder : sans elle, les versions
  installées refuseront les mises à jour suivantes) et dans le secret GitHub
  `TAURI_SIGNING_PRIVATE_KEY` ; la clé publique est dans `tauri.conf.json`. Les
  fichiers des Releases doivent être publics.
- L'application est signée « ad hoc », sans compte Apple Developer : au premier
  lancement d'un `.dmg` téléchargé, macOS la bloque. Tenter de l'ouvrir, puis
  **Réglages Système › Confidentialité et sécurité › Ouvrir quand même**. Ou, dans
  le Terminal : `xattr -dr com.apple.quarantine /Applications/SnapScreen.app`.
