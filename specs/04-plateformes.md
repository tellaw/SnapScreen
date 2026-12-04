# 04 — Plateformes

SnapScreen cible **macOS et Windows**. Les points marqués « à valider » doivent
être confirmés par les prototypes de la phase 0.

## Versions visées

| OS | Minimum | Architectures | Paquets |
|---|---|---|---|
| macOS | 14 Sonoma | Apple Silicon et Intel (binaire universel) | DMG signé et notarisé |
| Windows | 10 (22H2), 11 | x64, puis ARM64 | Installeur NSIS, version portable en P1 |

## État actuel

macOS : `.dmg` universel publié par GitHub, **signé « ad hoc », non notarisé**
(blocage au premier lancement ; autorisations probablement à réaccorder à chaque
version). Windows : non compilé, non essayé.

Écarts et constats sur macOS :

- L'application n'apparaît **jamais** dans le Dock ni `⌘Tab`, même avec un éditeur ouvert : c'est ce qui permet d'ouvrir ses fenêtres sur l'espace courant, y compris au-dessus d'une application en plein écran. Une fenêtre passée derrière se rappelle par la barre des menus.
- La permission **Accessibilité** est demandée à la première capture avec défilement.
- Capture par `xcap` / CoreGraphics et non ScreenCaptureKit (voir 03).

## Techniques par fonction

| Fonction | macOS | Windows |
|---|---|---|
| Capture image | ScreenCaptureKit | Windows.Graphics.Capture (repli GDI) |
| Liste des fenêtres | ScreenCaptureKit | Win32 (`EnumWindows`, DWM pour les bords réels) |
| Raccourcis globaux | Extension Tauri | Extension Tauri |
| Presse-papiers image | NSPasteboard | Presse-papiers Windows (PNG et DIB) |
| OCR | Vision | Windows.Media.Ocr (selon les langues installées) |
| Vidéo | ScreenCaptureKit + AVFoundation | WGC + Media Foundation + WASAPI |

La vidéo et l'OCR s'appuient sur les composants du système, pour ne pas embarquer
FFmpeg ni de moteur d'OCR.

## macOS

- Permission **Enregistrement de l'écran** obligatoire ; le système peut redemander une confirmation. L'assistant de premier lancement la guide et vérifie l'état.
- Permission **Accessibilité** seulement si le défilement automatique (CAP-11) est activé.
- Permission **Microphone** seulement pour la vidéo avec voix.
- Application de barre des menus, sans icône dans le Dock.
- L'overlay doit couvrir la barre des menus, le Dock et les applications en plein écran, sur tous les Spaces (à valider).
- Un identifiant de signature stable est nécessaire dès le développement, sinon les permissions sont à réaccorder après les reconstructions.
- Distribution hors Mac App Store ; signature et notarisation requièrent un compte Apple Developer payant.

## Windows

- WebView2 requis : présent sur Windows 11, installé au besoin par l'installeur sur Windows 10.
- DPI « per-monitor v2 » obligatoire pour les écrans à échelles mixtes.
- La bordure jaune affichée par Windows.Graphics.Capture ne peut pas toujours être désactivée, notamment sur Windows 10 (à valider pour la vidéo).
- La touche `Impr écran` peut être captée par l'outil du système : proposer de la réattribuer, sans l'imposer.
- Les fenêtres protégées apparaissent noires : le signaler plutôt que contourner.
- Capturer ou piloter une application lancée en administrateur peut être limité (UIPI) : à valider.
- Sans certificat de signature, SmartScreen affiche un avertissement.

## Environnements de test

Le développement se fait sur Mac. La CI compile et teste les deux OS, mais ne
remplace pas les essais réels. Une machine virtuelle Windows sur Apple Silicon
exécute Windows ARM64 : utile au quotidien, insuffisante pour valider le x64 et
les écrans multiples.

| Configuration | Obligatoire avant publication |
|---|---|
| macOS Apple Silicon, écran Retina + écran externe | Oui |
| macOS Intel | Au mieux |
| Windows 11 x64 physique, deux écrans à 100 % et 150 % | Oui |
| Windows 10 x64 | Oui |

## Linux

Reporté, sans échéance. L'interface `CaptureBackend` (voir
[03-architecture.md](03-architecture.md)) permet de l'ajouter plus tard ; Wayland
demandera alors une étude spécifique.
