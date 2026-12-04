# SnapScreen — spécifications

SnapScreen (nom de travail) est une application de bureau de capture d'écran et
d'annotation, légère et disponible sur **macOS et Windows**. Linux est reporté, sans échéance.

**Statut au 4 décembre 2026 : version 0.1.3 publiée, macOS uniquement.** Lots réalisés
dans [07-plan.md](07-plan.md), état de chaque exigence dans
[01-fonctionnalites.md](01-fonctionnalites.md). Le MVP n'est pas complet et Windows
n'a pas été essayé.

## En bref

| Sujet | Proposition |
|---|---|
| Socle | Tauri 2 (cœur en Rust, interface dans la webview du système) |
| Interface | Svelte 5 + TypeScript, éditeur sur canvas avec Konva |
| Capture | API natives de chaque OS, derrière une interface commune |
| Données | Tout en local, sans compte, sans télémétrie |
| MVP | Capture (zone, fenêtre, écran), éditeur d'annotations, copie et export, historique |
| Ensuite | OCR, capture avec défilement, GIF et vidéo |

## Documents

| Fichier | Contenu |
|---|---|
| [00-vision-et-perimetre.md](00-vision-et-perimetre.md) | Objectifs, utilisateurs, périmètre, exclusions |
| [01-fonctionnalites.md](01-fonctionnalites.md) | Exigences fonctionnelles et critères d'acceptation |
| [02-ux.md](02-ux.md) | Parcours, écrans, raccourcis |
| [03-architecture.md](03-architecture.md) | Pile technique, modules, flux, arborescence |
| [04-plateformes.md](04-plateformes.md) | Particularités macOS et Windows |
| [05-donnees-et-formats.md](05-donnees-et-formats.md) | Fichiers, historique, réglages |
| [06-qualite.md](06-qualite.md) | Performance, sécurité, accessibilité, tests |
| [07-plan.md](07-plan.md) | Phases, jalons, risques |
| [08-resultats-prototypes.md](08-resultats-prototypes.md) | Mesures, décisions et constats |

## Conventions

- Priorités : **P0** = MVP, **P1** = version 1.0, **P2** = après la 1.0.
- Chaque exigence a un identifiant stable (`CAP-01`, `EDI-03`…) à citer dans les commits et les tests.
- Les chiffres de performance sont des **objectifs**, pas des mesures.

## Questions ouvertes

Les specs retiennent un choix par défaut pour avancer ; chacun peut être changé.

| # | Question | Hypothèse retenue |
|---|---|---|
| Q1 | Usage personnel, open source ou produit commercial ? | Dépôt public `tellaw/SnapScreen` ; licence à choisir |
| Q2 | La vidéo est-elle indispensable dès la première version ? | Non : images d'abord, vidéo en P2 |
| Q3 | Avez-vous accès à une machine Windows x64 pour les essais ? | Machine virtuelle et CI au quotidien, machine physique avant publication |
| Q4 | Budget pour la signature des binaires (compte Apple Developer, certificat Windows) ? | Compte Apple oui ; certificat Windows plus tard |
| Q5 | Langues de l'interface ? | Français et anglais (français seul aujourd'hui) |
| Q6 | Nom définitif ? | « SnapScreen » (disponibilité non vérifiée) |
