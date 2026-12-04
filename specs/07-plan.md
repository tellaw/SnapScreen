# 07 — Plan de réalisation

Les durées sont des ordres de grandeur pour **une personne à plein temps**
connaissant déjà Rust et le web. Elles seront révisées après la phase 0.

## Prérequis

- Rust (rustup), Node.js et Xcode : présents sur le poste actuel.
- Intégration continue avec des exécuteurs macOS et Windows.
- Une machine virtuelle Windows, puis une machine x64 physique avant publication.

## Lots réalisés (au 4 décembre 2026)

Tous sur macOS ; Windows n'a été ni compilé ni essayé.

| Lot | Contenu | Exigences |
|---|---|---|
| L1 — Prototype de capture | Projet Tauri 2 + Svelte, barre des menus, raccourcis globaux, sélection préchauffée, banc de mesure | CAP-01, APP-01, APP-02 |
| L2 — Bibliothèque | Historique, vignettes, ouverture, corbeille, Finder | BIB-01, BIB-02 |
| L3 — Éditeur | Premier éditeur, puis éditeur « B+ » (formes, bulles, flèches, texte encadré, étapes, tampons, flou, projecteur, loupe, inspecteur, annulation) ; retour à la bibliothèque | EDI-01 à 14 |
| L4 — Modes de capture | Fenêtre et écran, barre de capture « E », délai, actions après capture | CAP-03 à 05, CAP-08 |
| L5 — Tri et sortie rapide | Recherche, filtres, étiquettes, description, favoris, copie et export PNG/JPEG/WebP en un clic | BIB-04, OUT-01, OUT-02 |
| L6 — Dossiers et import | Dossiers et sous-dossiers, import d'images | BIB-06, BIB-07 |
| L7 — Intégration macOS | Application de barre des menus sans Dock, fenêtres sur l'espace courant, menus dans la bibliothèque | APP-01 |
| L8 — Publication | Numéro de version (bouton **?**), `npm run release`, workflow GitHub, `.dmg` universel dans les Releases | — |
| L9 — Défilement | Zone ou fenêtre, défilement automatique, raccord par bandes, aperçu flottant, pause et fin | CAP-10 (partiel), CAP-11 |
| L10 — Mises à jour | Vérification au lancement et depuis le menu, archive signée, `latest.json` publié | APP-07 |
| L11 — Application bien installée | Instance unique, fenêtre des réglages et d’accueil, raccourcis réglables, lancement à la session, mises à jour désactivables | APP-01 à 04, APP-07, SEC-01 |
| Ajout — Recadrage rapide | Cadre à poignées autour de l’image dans l’éditeur | EDI-19 |
| Ajout — Dock et menu | Icône du Dock et menu du haut avec les fenêtres de travail | APP-01 |
| Ajout — Loupe revue | Zone entourée puis agrandie à côté, reliée ; rectangle ou ronde | EDI-14 |

Vérifications : 24 tests Rust, 32 tests TypeScript, vérification des types. Releases
publiées : 0.1.1 à 0.1.3 ; la 0.1.3 est la première à contenir `latest.json`.

### Reste pour le MVP (P0)

- Capture : ajustement au pixel (CAP-02), tous les écrans (CAP-04), curseur (CAP-06), répétition (CAP-07).
- Éditeur et sortie : redimensionnement (EDI-08), coller une image (EDI-11), qualité (OUT-02), modèle de nom (OUT-04), glisser-déposer (OUT-05), fichier projet (OUT-03).
- Bibliothèque : rétention (BIB-03).
- Application : anglais et thèmes (APP-05, APP-06).
- Windows.

### À valider sur la version installée

- Mise à jour automatique d'une version vers la suivante.
- Autorisations après mise à jour.
- Lancement à l'ouverture de session, et bouton « Relancer SnapScreen » de l'accueil.

## Lots à venir

| Lot | Contenu | Exigences |
|---|---|---|
| L12 — Signature Apple | Certificat Developer ID et notarisation dans le workflow (compte Apple Developer requis) | Q4 |
| L13 — Précision de capture | Loupe et ajustement aux flèches, tous les écrans, curseur, répétition | CAP-02, 04, 06, 07 |
| L14 — Sortie | Glisser-déposer depuis l'éditeur, coller une image, redimensionner, qualité d'export, modèle de nom | EDI-08, 11, OUT-02, 04, 05 |
| L15 — Données | Rétention, fichier projet `.snapscreen` | BIB-03, OUT-03 |
| L16 — Anglais et thèmes | Traduction, thème clair, sombre ou système | APP-05, 06 |

L12 à L16 terminent le MVP sur macOS. Viennent ensuite Windows, puis la 1.0.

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
