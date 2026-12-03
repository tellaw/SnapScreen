# 03 — Architecture

## Choix du socle

| Option | Poids | Multiplateforme | Éditeur riche | Verdict |
|---|---|---|---|---|
| **Tauri 2 (Rust + webview système)** | Faible | Oui | Facile (canvas, HTML) | **Retenu** |
| Electron | Élevé (Chromium embarqué) | Oui | Facile | Contraire à l'objectif de légèreté |
| Qt (C++ ou Python) | Moyen | Oui | Bon | Licence et empaquetage plus lourds |
| Rust natif (egui, Slint) | Très faible | Oui | Texte riche et IME à construire en partie | Trop coûteux pour l'éditeur |

Contrepartie de Tauri : deux moteurs de rendu différents (WebView2 et
WKWebView). Les tests visuels doivent couvrir les deux.

Deux applications natives distinctes (Swift et C#) seraient envisageables pour
deux OS, mais doubleraient le développement de l'éditeur.

## Pile

| Couche | Choix |
|---|---|
| Coquille | Tauri 2 et ses extensions (raccourcis globaux, instance unique, démarrage auto, presse-papiers, mise à jour) |
| Cœur | Rust stable |
| Interface | Svelte 5, TypeScript, Vite |
| Canvas | Konva (objets, poignées, export) |
| Capture | `xcap` comme base à évaluer, complétée par les API natives (voir 04) |
| Liaisons natives | `objc2` (macOS), `windows` (Windows) |
| Images | crate `image`, encodeurs WebP/PNG |
| Base locale | SQLite (`rusqlite`), recherche FTS5 |
| Journalisation | `tracing`, fichiers locaux avec rotation |

Les dépendances GPL/AGPL sont exclues (point à vérifier en particulier pour les
bibliothèques d'encodage GIF), et `cargo-deny` le contrôle en intégration continue.

## Vue d'ensemble

```
┌─────────────────────── Webviews ───────────────────────┐
│   Overlay            Éditeur              Réglages     │
└──────────┬──────────────┬─────────────────────┬────────┘
           │   commandes et événements Tauri    │
┌──────────┴──────────────┴─────────────────────┴────────┐
│ app        : barre système, fenêtres, raccourcis, CLI  │
│ capture    : trait CaptureBackend                      │
│   ├─ macos   (ScreenCaptureKit)                        │
│   └─ windows (Windows.Graphics.Capture)                │
│ imaging    : recadrage, assemblage, encodage           │
│ library    : SQLite, fichiers, rétention               │
│ ocr        : trait OcrEngine (P1)                      │
│ recorder   : trait Recorder (P2)                       │
└────────────────────────────────────────────────────────┘
```

## Interface de capture (esquisse)

```rust
pub struct Capabilities {
    pub window_shadow: bool,
    pub system_audio: bool,
    pub auto_scroll: bool,
}

pub trait CaptureBackend: Send + Sync {
    fn capabilities(&self) -> Capabilities;
    fn monitors(&self) -> Result<Vec<Monitor>, CaptureError>;
    fn windows(&self) -> Result<Vec<WindowInfo>, CaptureError>;
    fn capture(&self, req: CaptureRequest) -> Result<Frame, CaptureError>;
}
```

L'interface lit `capabilities()` pour masquer ou remplacer ce que l'OS ne permet
pas. Aucun test sur le nom de l'OS dans le code de l'interface.

## Flux d'une capture de zone

1. Raccourci reçu par le cœur.
2. Capture de tous les moniteurs en pixels physiques, **avant** d'afficher l'overlay.
3. Affichage des overlays avec l'image figée.
4. L'overlay renvoie un rectangle (moniteur + coordonnées logiques).
5. Le cœur convertit en pixels physiques, découpe, écrit dans la bibliothèque.
6. Exécution des actions : éditeur, copie, enregistrement.

Les images passent au webview par un protocole personnalisé ou en binaire,
**jamais en base64 dans du JSON**.

## Éditeur

- Un document = une image de base + une liste ordonnée d'objets (JSON).
- L'état est la source de vérité ; Konva n'est que la vue.
- Annulation par commandes inversibles.
- L'aplatissement pour l'export se fait dans le webview à la résolution native ; le cœur encode et écrit.
- Le modèle de document ne dépend ni de Svelte ni de Konva, pour être testable seul.

## Sécurité du webview

- CSP stricte, aucune ressource distante.
- Permissions Tauri minimales, définies par fenêtre.
- Les commandes n'acceptent pas de chemins arbitraires : l'enregistrement hors bibliothèque passe par la boîte de dialogue du système.

## Arborescence proposée

```
snapscreen/
├── specs/
├── src/                      # interface
│   ├── overlay/
│   ├── editor/
│   │   ├── model/            # document, commandes (TS pur)
│   │   ├── tools/
│   │   └── components/
│   ├── settings/
│   └── lib/                  # IPC typé, i18n, thème
├── src-tauri/
│   ├── src/                  # app, commandes, CLI
│   └── crates/
│       ├── capture/
│       ├── imaging/
│       ├── library/
│       ├── ocr/              # P1
│       └── recorder/         # P2
├── tests/e2e/
└── .github/workflows/
```
