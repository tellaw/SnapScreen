# 07 — Plan de réalisation

Les durées sont des ordres de grandeur pour **une personne à plein temps**
connaissant déjà Rust et le web. Elles seront révisées après la phase 0.

## Prérequis

- Rust (rustup), Node.js et Xcode : présents sur le poste actuel.
- Intégration continue avec des exécuteurs macOS et Windows.
- Une machine virtuelle Windows, puis une machine x64 physique avant publication.

## Phases

| Phase | Durée | Contenu | Exigences | Condition de sortie |
|---|---|---|---|---|
| 0 — Prototypes | 1 sem. | Lever les risques techniques | — | Décisions écrites dans `specs/` |
| 1 — Socle | 1 sem. | Projet Tauri, barre des menus et zone de notification, raccourcis, réglages, CI sur 2 OS | APP-01 à 03, 05, 06 | Paquets produits par la CI |
| 2 — Capture | 2–3 sem. | Backends, overlay, multi-écrans, permissions | CAP-01 à 08, APP-04 | Matrice manuelle passée |
| 3 — Éditeur | 4–5 sem. | Modèle de document, outils, annulation | EDI-01 à 12 | Images de référence au vert |
| 4 — Sortie et historique | 2 sem. | Presse-papiers, export, projet, bibliothèque | OUT-01 à 05, BIB-01 à 03 | **MVP 0.1** utilisable au quotidien |
| 5 — Version 1.0 | 5–7 sem. | Effets, préréglages, OCR, défilement, ligne de commande, PDF, signature, mises à jour | Tous les P1 | **1.0** publiée |
| 6 — Vidéo et plus | 6 sem. et plus | GIF, vidéo, combinaison, floutage automatique | P2 | **1.x** |

MVP : environ **10 à 12 semaines**. Version 1.0 : environ **15 à 19 semaines**.

## Phase 0 : prototypes

Chacun est jetable et répond à une question.

| # | Question | Succès si | Sinon |
|---|---|---|---|
| P0-1 | `xcap` suffit-il sur macOS et Windows ? | Pixels exacts, échelles mixtes, fenêtres | Backends natifs |
| P0-2 | Latence et mémoire d'un overlay webview ? | Budgets de 06 tenus, plein écran macOS couvert | Overlay natif, ou budgets révisés |
| P0-3 | Konva fluide sur WKWebView et WebView2 avec une image 4K ? | ≥ 50 images/s | Canvas multicouche maison ou autre bibliothèque |
| P0-4 | Copier une image sur les deux OS ? | Collage correct, transparence comprise | Module presse-papiers dédié |

## Découpage du premier lot

1. Initialiser le dépôt git et le projet Tauri 2 + Svelte.
2. P0-1 sur macOS : capturer les écrans et les enregistrer en PNG.
3. P0-2 : overlay de sélection et mesure de latence.
4. P0-3 : canvas avec image 4K et 100 objets.
5. Rejouer P0-1 à P0-3 sur Windows, puis P0-4 sur les deux OS.
6. Mettre à jour 03 et 04 avec les résultats.

## Risques

| Risque | Impact | Probabilité | Réponse |
|---|---|---|---|
| Windows testé tard (développement sur Mac) | Défauts découverts en fin de phase | Moyenne | CI dès la phase 1 ; essais Windows à chaque phase |
| Overlay webview trop lent | Objectif « rapide » manqué | Moyenne | P0-2 ; overlay natif |
| Permissions macOS mal comprises | Captures vides au premier usage | Moyenne | Assistant de premier lancement (APP-04) |
| Écarts entre WKWebView et WebView2 | Rendu ou performances différents | Moyenne | P0-3 ; images de référence sur les deux |
| Échelles DPI mixtes | Zones décalées | Moyenne | Géométrie isolée et testée |
| Capture avec défilement peu fiable (en-têtes fixes, animations) | Assemblage faux | Moyenne | Défilement manuel, aperçu, correction |
| Vidéo : deux chaînes distinctes | Dérive du planning | Élevée | Repoussée en phase 6 ; GIF en premier |
| Périmètre trop large (« tout faire ») | Jamais fini | Élevée | Livrer le MVP, puis prioriser à l'usage |
| Coût de signature | Alertes à l'installation | Certaine sans budget | Voir Q4 dans le README |
