# 06 — Qualité

## Budgets de performance

Objectifs à mesurer dès la phase 0, sur une machine de milieu de gamme.

| Mesure | Objectif |
|---|---|
| Installeur, par architecture (hors WebView2 ; le DMG universel peut atteindre le double) | ≤ 15 Mo |
| Mémoire au repos, tous processus webview compris | ≤ 120 Mo |
| Processeur au repos | ~0 % |
| Raccourci → overlay utilisable (1 écran 4K) | ≤ 200 ms |
| Validation de la zone → éditeur utilisable | ≤ 500 ms |
| Démarrage à froid jusqu'à l'icône | ≤ 1 s |
| Manipulation d'un objet, image 4K avec 100 objets | ≥ 50 images/s |

Les budgets de mémoire et de latence se contredisent : un overlay préchauffé est
rapide mais occupe un webview. La phase 0 mesure les deux et tranche. Si la
latence reste hors budget, l'alternative est un overlay natif.

### Observé (macOS, Apple M2, un écran 2560 × 1600)

| Mesure | Observation | Réserve |
|---|---|---|
| `.dmg` universel 0.1.3 | 8,4 Mo | Dans le budget |
| Raccourci → overlay | Environ 180 à 200 ms | Essais isolés en version de développement |
| Pas de défilement | Environ 1,5 s | Version de développement ; compilée non mesurée |
| Mémoire au repos | Voir 08 | Mesurée avant l'éditeur et la bibliothèque |

Processeur au repos, démarrage à froid, ouverture de l'éditeur et fluidité à
100 objets : non mesurés.

## Sécurité et vie privée

| ID | Exigence |
|---|---|
| SEC-01 | Aucune connexion réseau, hors vérification de mise à jour désactivable |
| SEC-02 | Aucune télémétrie ni rapport de plantage automatique |
| SEC-03 | L'export aplatit les masques ; le flou par défaut est assez fort pour que le texte ne soit pas reconstituable, et un cache opaque est proposé pour les secrets |
| SEC-04 | Les métadonnées d'export ne contiennent ni nom d'utilisateur, ni nom de machine, ni titre de fenêtre |
| SEC-05 | Mises à jour signées, signature vérifiée avant installation |
| SEC-06 | Dépendances auditées en intégration continue (`cargo-audit`, `cargo-deny`, `npm audit`) |
| SEC-07 | Projets et images importés traités comme non fiables |

État : la seule connexion réseau est la vérification de mise à jour, désactivable
dans les Réglages (SEC-01) ; SEC-05 en place ; audit des dépendances (SEC-06) absent.

## Accessibilité

Navigation complète au clavier, focus visible, contrastes conformes au niveau AA,
libellés pour lecteurs d'écran, respect de la réduction des animations.

## Fiabilité

- Aucune capture perdue après un plantage de l'éditeur.
- Une erreur de capture ne ferme jamais l'application.
- Le débranchement d'un écran pendant la sélection annule proprement.

## Stratégie de test

| Niveau | Cible | Outil |
|---|---|---|
| Unitaire Rust | Géométrie multi-écrans, DPI, assemblage, bibliothèque | `cargo test` |
| Unitaire TS | Modèle de document, annulation, sérialisation | Vitest |
| Rendu | Images de référence par outil, avec tolérance | Playwright |
| Bout en bout | Parcours principal avec un backend de capture simulé | WebDriver (Windows seul : `tauri-driver` ne couvre pas macOS) |
| Manuel | Capture réelle, permissions, raccourcis | Matrice de [04-plateformes.md](04-plateformes.md) |

La capture réelle est peu testable en intégration continue : le backend simulé
couvre la logique, la matrice manuelle couvre l'OS.

## Définition de « terminé »

Exigence implémentée, critère d'acceptation vérifié sur macOS et Windows (ou limite
documentée), tests au vert, textes traduits, specs à jour.
