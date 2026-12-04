# 05 — Données et formats

## État actuel (lot L11)

| Donnée | Emplacement sur macOS |
|---|---|
| Captures et images importées | `~/Pictures/SnapScreen/Capture-<ms>.png` |
| Détails (type, application, nom, description, étiquettes, favori, dossier) | `~/Library/Application Support/app.snapscreen.desktop/metadata/<image>.json` |
| Annotations | Même dossier, `documents/` |
| Liste des dossiers (virtuels) | Même dossier, `folders.json` |
| Réglages | `settings.json` : `delaySeconds`, `openEditor`, `copy`, `shortcuts` (touches physiques et lettre affichée), `checkUpdates`, `welcomed` |
| Exports | `~/Téléchargements` |
| Dernier style de chaque outil | Stockage local du webview |

Types de capture : `region`, `window`, `screen`, `scroll`, `copy`, `import`.

Document d'annotations en `formatVersion` 2 : `items` et `crop` ; les documents de
version 1 sont convertis à l'ouverture (`src/editor/model/`).

Le format de projet, la base SQLite, la rétention et les réglages étendus
ci-dessous restent **à faire**.

## Emplacements

| Donnée | Emplacement |
|---|---|
| Réglages | Dossier de configuration de l'OS, `settings.json` |
| Bibliothèque | Dossier de données de l'application (déplaçable) |
| Exports | Choisi par l'utilisateur, par défaut `Images/SnapScreen` |
| Journaux | Dossier de journaux de l'OS, sans contenu d'image ni texte OCR |

## Format de projet `.snapscreen`

Archive ZIP :

```
projet.snapscreen
├── manifest.json     # version du format, dates, dimensions, échelle
├── base.png          # capture d'origine
├── document.json     # objets
├── assets/           # images collées, tampons utilisés
└── preview.png       # image aplatie
```

```json
{
  "formatVersion": 1,
  "canvas": { "width": 1280, "height": 720, "crop": null },
  "objects": [
    { "id": "o1", "type": "arrow", "points": [100, 200, 340, 260],
      "style": { "stroke": "#E5484D", "width": 6, "head": "end" } },
    { "id": "o2", "type": "step", "x": 360, "y": 270, "number": 1 },
    { "id": "o3", "type": "blur", "x": 40, "y": 40, "width": 220, "height": 32,
      "mode": "pixelate", "strength": 12 }
  ]
}
```

Règles :

- Les coordonnées sont en pixels de l'image de base.
- Un lecteur refuse une `formatVersion` supérieure à la sienne, avec un message clair.
- Les types inconnus sont conservés à la réécriture.
- La lecture borne la taille décompressée et rejette les chemins qui sortent de l'archive.

**Attention :** un projet contient l'image d'origine, donc les données masquées.
Pour partager, il faut exporter une image. L'interface l'indique dès qu'un projet
contenant un flou est enregistré hors de la bibliothèque.

## Bibliothèque

```sql
CREATE TABLE captures (
  id          TEXT PRIMARY KEY,
  created_at  INTEGER NOT NULL,
  title       TEXT,
  mode        TEXT NOT NULL,      -- region, window, screen, scroll, video
  source_app  TEXT,
  width       INTEGER NOT NULL,
  height      INTEGER NOT NULL,
  path        TEXT NOT NULL,      -- relatif à la racine de la bibliothèque
  favorite    INTEGER NOT NULL DEFAULT 0,
  ocr_text    TEXT,
  deleted_at  INTEGER
);
CREATE TABLE tags (capture_id TEXT NOT NULL, name TEXT NOT NULL,
                   PRIMARY KEY (capture_id, name));
```

- Écriture atomique (fichier temporaire puis renommage) et sauvegarde automatique de l'éditeur.
- La base est reconstructible à partir des fichiers ; seules les étiquettes et les favoris y sont propres, et ils sont donc aussi recopiés dans les manifestes.
- Rétention par défaut : 90 jours ou 2 Go, favoris exclus.
- Les migrations de schéma sont versionnées.

## Réglages (extrait)

```json
{
  "version": 1,
  "language": "system",
  "theme": "system",
  "capture": { "includeCursor": false, "delaySeconds": 0, "afterCapture": ["editor"] },
  "shortcuts": { "region": "Ctrl+Shift+1", "window": "Ctrl+Shift+2",
                 "screen": "Ctrl+Shift+3", "repeat": "Ctrl+Shift+4" },
  "export": { "format": "png", "quality": 90, "nameTemplate": "Capture {date} {time}" },
  "library": { "maxAgeDays": 90, "maxSizeMb": 2048 }
}
```
