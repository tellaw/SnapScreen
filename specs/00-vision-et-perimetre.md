# 00 — Vision et périmètre

## Vision

Capturer, annoter et partager une image en moins de dix secondes, avec un outil
qui démarre vite, pèse peu et se comporte de la même façon sur macOS et Windows.

## Utilisateurs visés

| Profil | Besoin principal |
|---|---|
| Développeur, testeur | Illustrer un bug : zone, flèche, texte, copier-coller dans un ticket |
| Support, formateur | Rédiger une procédure : étapes numérotées, mise en évidence |
| Rédacteur de documentation | Captures homogènes, redimensionnées, avec historique |
| Tout utilisateur | Masquer une donnée sensible avant de partager |

## Principes

1. **Léger** : peu de mémoire au repos, installeur compact, pas de moteur de navigateur embarqué.
2. **Rapide** : le raccourci clavier ouvre la sélection sans délai perceptible.
3. **Local** : aucune image ne quitte la machine sans action explicite.
4. **Non destructif** : les annotations restent modifiables tant que le projet est conservé.
5. **Honnête sur les OS** : quand un système interdit une fonction, l'interface le dit et propose l'alternative.

## Périmètre

| Fonction | Priorité |
|---|---|
| Capture zone, fenêtre, écran, multi-écrans, retardateur | P0 |
| Éditeur : flèche, formes, texte, surligneur, flou, recadrage | P0 |
| Outil « étapes » numérotées | P0 |
| Copie presse-papiers, export PNG/JPEG/WebP | P0 |
| Historique des captures | P0 |
| Icône de barre système et raccourcis globaux | P0 |
| Bulles, tampons, loupe, effets (ombre, bordure, bord déchiré) | P1 |
| Préréglages de capture | P1 |
| Recherche et étiquettes dans la bibliothèque | P1 |
| OCR (extraction de texte) | P1 |
| Capture avec défilement (panorama) | P1 |
| Combinaison d'images, modèles | P2 |
| Enregistrement GIF et vidéo (micro, son système), découpe | P2 |
| Floutage automatique des données sensibles | P2 |
| Simplification d'interface, déplacement ou édition de texte dans l'image | P2, à étudier |

## Hors périmètre

- Hébergement en ligne, comptes, collaboration.
- Montage vidéo avancé (pistes, transitions).
- Linux (reporté), versions mobiles et extension navigateur.
- Lecture des formats propriétaires d'autres outils.

## Identité

L'application a sa propre identité : elle ne reprend **ni le nom, ni le logo, ni
les icônes, ni les ressources graphiques** d'un autre produit.

## Critères de réussite de la 1.0

- Le parcours « raccourci → zone → flèche et texte → coller ailleurs » prend moins de 10 s.
- Les exigences P0 et P1 passent sur macOS et Windows, aux limites documentées près dans [04-plateformes.md](04-plateformes.md).
- Les budgets de [06-qualite.md](06-qualite.md) sont mesurés et respectés.
