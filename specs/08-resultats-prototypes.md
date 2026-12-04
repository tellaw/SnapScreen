# 08 — Résultats des prototypes

## Constats depuis les prototypes (3 et 4 décembre 2026)

- **Autorisation d'écran** accordée depuis : captures réelles vérifiées à l'usage ; l'overlay s'affiche en 180 à 200 ms environ (essais isolés). La réserve ci-dessous ne vaut que pour la série de mesures initiale.
- **Espaces macOS** : une application présente dans le Dock voit ses nouvelles fenêtres rangées sur un autre bureau qu'un espace en plein écran. Rester « accessoire » règle le problème. La tentative de panneau non activant pour la sélection a été abandonnée.
- **Retour dans le Dock** : sur un espace en plein écran, passer l'application en « régulière » fait basculer macOS sur un autre bureau, même fenêtre déjà affichée. Elle reste donc accessoire là, détecté par une interface privée du serveur de fenêtres (`CGSSpaceGetType`). Sur un bureau ordinaire, la bascule ne déplace rien, mais le menu du haut reste celui de l'application précédente tant que le Dock n'a pas pris puis rendu la main.
- **Défilement** : la barre d'outils translucide de Chrome interdit de comparer des en-têtes strictement ; sur un site d'actualité, décor fixe et colonne collante imposent un raccord par bandes. Essais : page de 200 lignes entière (21 042 px) ; 20minutes.fr jusqu'à 17 714 px.
- **Limites du défilement** : éléments fixes répétés ; arrêt si le contenu bouge seul (carrousel, publicité) ; faire défiler soi-même pendant la capture peut rompre le raccord.

Mesures du 3 décembre 2026. Poste : MacBook Apple M2, 16 Go, macOS 27.2.1, un
écran 2560 × 1600 px (1280 × 800 points). Versions : Rust 1.100.1, Tauri 2.13,
`xcap` 0.9.11. Windows n'a pas été essayé.

**Réserve principale :** l'autorisation « Enregistrement de l'écran » n'était pas
accordée au binaire mesuré. Les images capturées ne contenaient pas l'écran réel.
Les durées de transfert et de dessin portent sur une image de taille réelle ; la
durée de capture et l'exactitude des pixels restent **à mesurer**.

## P0-2 : fenêtre de sélection

15 essais par mode. Durée du déclenchement à l'image affichée (deux
`requestAnimationFrame` après l'affichage) ; le délai de remise du raccourci par
l'OS n'est pas compris.

| Durée (ms) | Préchauffé | À la demande |
|---|---|---|
| Premier essai | 142 | 378 |
| Médiane des suivants | 103 | 191 |
| Maximum des suivants | 114 | 193 |
| dont capture (médiane, non représentative) | 27 | 28 |
| dont transfert des pixels | 13 | 6 |
| dont dessin | 3 | 3 |

| Mémoire (Mo, empreinte physique) | Préchauffé | À la demande | Budget |
|---|---|---|---|
| Repos avant la première capture | 94 | 18 | ≤ 120 |
| Pendant la sélection | 185 | 190 | — |
| Repos après 15 captures | 111 | 62 | ≤ 120 |

La mémoire additionne le processus de l'application et les processus dont macOS
le tient pour responsable (WebKit et services associés).

Lors d'une série antérieure, avant libération du canvas à la fermeture, le mode
préchauffé restait à 130 Mo après usage.

### Décision proposée

**Retenir le mode préchauffé.** Il tient les deux budgets sur ce poste, alors que
le mode à la demande dépasse 200 ms au premier essai et n'a presque pas de marge
ensuite. L'overlay natif n'est pas nécessaire à ce stade.

### Vérifié

- La fenêtre couvre tout l'écran (origine 0,0, 1280 × 800, niveau `NSScreenSaverWindowLevel`), dans les deux modes, après correction d'un décalage en mode à la demande.
- Une sélection tracée à la souris produit un PNG recadré dans `~/Pictures/SnapScreen`.
- Application empaquetée : environ 4,2 Mo (`.app`, Apple Silicon seul).

### Non vérifié

- Écran 4K, plusieurs écrans, échelles mixtes.
- Recouvrement visuel d'une application en plein écran, du Dock et de la barre des menus.
- Raccourci global déclenché au clavier (le banc appelle la même fonction directement).
- Processeur au repos, démarrage à froid.

## P0-1 : `xcap` sur macOS (non conclu)

- Écran détecté avec la bonne échelle ; image de 2560 × 1600 px.
- 20 captures sans autorisation : médiane 11 ms (hors application).
- Sans autorisation, la capture **réussit** et renvoie une image sans le contenu de l'écran : l'application doit tester l'autorisation avant de capturer (APP-04). Le prototype la demande mais ne bloque pas encore la capture.
- `xcap` utilise `CGWindowListCreateImage`, ancienne API qu'Apple a remplacée par ScreenCaptureKit. **Recommandation :** écrire le backend macOS sur ScreenCaptureKit, comme prévu en [04](04-plateformes.md), et garder `xcap` pour le prototype.

## Autorisation macOS pendant le développement

La signature locale (« ad hoc ») change à chaque compilation : macOS ne reconnaît
plus l'application et l'autorisation accordée ne s'applique plus. Pour repartir
d'un état propre :

```sh
tccutil reset ScreenCapture app.snapscreen.desktop
```

puis relancer l'application, accorder l'autorisation et ne pas recompiler avant
la mesure. La solution durable est une identité de signature stable (certificat
« Apple Development » créé via Xcode) ; aucune n'est installée sur le poste.

## Reproduire

```sh
npm install
npm run tauri build -- --bundles app
python3 bench/measure.py 15
cargo run --release --manifest-path src-tauri/Cargo.toml -p snapscreen-capture --example probe -- /tmp/probe
```

La dernière commande dépend de l'autorisation accordée au terminal.
