# 01 — Exigences fonctionnelles

**État au 4 décembre 2026 (lot L11), sur macOS uniquement** : ✅ fait,
🟡 partiel, ⬜ à faire. « Fait » signifie implémenté ; la définition de
« terminé » de [06](06-qualite.md) (deux OS, traductions) n'est atteinte pour
aucune exigence. Les lots sont listés dans [07-plan.md](07-plan.md).

## Capture (`CAP`)

| ID | Prio | Exigence | Critère d'acceptation | État | Remarque |
|---|---|---|---|---|---|
| CAP-01 | P0 | Capture d'une zone rectangulaire | L'écran est figé, la sélection se trace à la souris, les dimensions s'affichent, `Échap` annule | ✅ | Dimensions affichées, `Échap` annule |
| CAP-02 | P0 | Ajustement au pixel | Loupe près du curseur ; flèches = 1 px, `Maj`+flèches = 10 px | ✅ | Loupe près du curseur pendant le tracé ; flèches 1 px, `Maj` 10 px |
| CAP-03 | P0 | Capture d'une fenêtre | La fenêtre survolée est surlignée ; un clic la capture | ✅ | Surlignage au survol ; fenêtre capturée seule |
| CAP-04 | P0 | Capture d'un écran ou de tous les écrans | Résolution physique conservée, y compris avec des échelles différentes | 🟡 | Écran surligné au survol, capturé au clic ; pas « tous les écrans » ; multi-écrans non essayé |
| CAP-05 | P0 | Retardateur 3, 5 ou 10 s | Décompte visible, absent de l'image, annulable | ✅ | Aucun, 3, 5, 10 s choisis dans la barre |
| CAP-06 | P0 | Option « inclure le curseur » | Activable dans les réglages | ⬜ |  |
| CAP-07 | P0 | Répéter la dernière capture | Même mode et même zone | ✅ | `⌃⇧5` et menus ; même zone, écran, fenêtre ou défilement, gardés après redémarrage |
| CAP-08 | P0 | Action après capture | Au choix : ouvrir l'éditeur, copier, enregistrer (cumulables) | ✅ | Éditeur et copie cumulables ; toute capture est enregistrée |
| CAP-09 | P1 | Préréglages | Mode + délai + curseur + action + raccourci, enregistrés sous un nom | ⬜ |  |
| CAP-10 | P1 | Capture avec défilement | Défilement manuel par l'utilisateur, assemblage vertical automatique, aperçu avant validation | 🟡 | Remplacé par le défilement automatique (CAP-11) : pas de mode manuel, aperçu pendant la capture et non validation avant |
| CAP-11 | P2 | Défilement automatique | Avec la permission Accessibilité sur macOS | ✅ | Fenêtre cliquée ou zone tracée ; pause à la souris, « Terminer la capture » ; limites en 08 |
| CAP-12 | P1 | Ligne de commande | `snapscreen capture <region\|window\|screen> [--delay N] [--output F]` pilote l'instance en cours | ⬜ |  |

La sélection, le décompte et l'aperçu du défilement n'apparaissent jamais dans les
images capturées. La bibliothèque et les éditeurs, s'ils sont visibles, peuvent être
capturés comme toute fenêtre.

## Éditeur (`EDI`)

| ID | Prio | Exigence | Critère d'acceptation | État | Remarque |
|---|---|---|---|---|---|
| EDI-01 | P0 | Sélection, déplacement, redimensionnement, rotation des objets | Sélection multiple avec `Maj` | ✅ | Rotation pour formes, texte, tampons et tracés |
| EDI-02 | P0 | Flèche et ligne | Couleur, épaisseur, têtes ; extrémités déplaçables | ✅ | Plusieurs styles de flèches |
| EDI-03 | P0 | Rectangle, ellipse | Contour et remplissage réglables, `Maj` contraint les proportions | ✅ |  |
| EDI-04 | P0 | Texte | Édition en place, police, taille, couleur, fond, accents et saisie IME | ✅ | Plus : cadres autour du texte (rectangle, carré, rond, bulles, note) ; saisie IME non essayée |
| EDI-05 | P0 | Surligneur et crayon | Le surligneur ne masque pas le texte en dessous | ✅ |  |
| EDI-06 | P0 | Flou et pixellisation | L'export ne contient plus les pixels d'origine (voir SEC-03) | ✅ |  |
| EDI-07 | P0 | Étapes numérotées | Numéro incrémenté à chaque clic, renumérotation après suppression | ✅ | Numéro déduit de l’ordre : renumérotation automatique ; badges en plus |
| EDI-08 | P0 | Recadrage et redimensionnement | Recadrage réversible ; redimensionnement en px ou % | 🟡 | Recadrage réversible ; pas de redimensionnement de l’image |
| EDI-09 | P0 | Annuler / rétablir | Au moins 100 niveaux par document | ✅ | 200 niveaux |
| EDI-10 | P0 | Zoom et panoramique | 10 % à 800 %, « ajuster à la fenêtre » | ✅ | 10 à 800 %, ajuster à la fenêtre |
| EDI-11 | P0 | Ordre, duplication, copier-coller d'objets | Y compris coller une image externe comme objet | ✅ | Ordre, duplication, copier-coller d’objets et d’images venues du presse-papiers |
| EDI-12 | P0 | Styles mémorisés | Chaque outil retrouve son dernier style | ✅ |  |
| EDI-13 | P1 | Bulles, tampons | Tampons fournis + import PNG/SVG | 🟡 | Bulles et tampons (émojis) ; pas d’import PNG/SVG |
| EDI-14 | P1 | Loupe et projecteur | Agrandir une partie ; assombrir le reste | ✅ | Loupe : on entoure une zone, sa copie agrandie se pose à côté, reliée par un trait ; rectangle ou ronde ; ce qui est flouté reste flou une fois grossi |
| EDI-15 | P1 | Effets d'image | Bordure, ombre, coins arrondis, bord déchiré, filigrane | 🟡 | Ombres sur les objets seulement ; ni bordure, ni bord déchiré, ni filigrane |
| EDI-16 | P1 | Styles favoris | Enregistrer, nommer, appliquer en un clic | ✅ | « Mes styles » dans l’inspecteur : enregistrer, nommer, appliquer, oublier |
| EDI-17 | P1 | Découpe de bande | Supprimer une bande horizontale ou verticale et recoller | ⬜ |  |
| EDI-18 | P2 | Combiner des images, modèles | Plusieurs captures sur un même canvas | ⬜ |  |
| EDI-19 | P1 | Recadrage rapide par le cadre de l’image | Cadre à poignées, partie retirée grisée ; `⌘S` ou bouton ; l’original part à la corbeille | ✅ | Contrairement à EDI-08, retire réellement les pixels ; cadre masqué tant qu’un objet est sélectionné |
| EDI-20 | P1 | Passer d’une capture à l’autre depuis l’éditeur | Miniatures en bas, repliables ; un clic change de capture sans perdre les annotations | ✅ | Bande dépliée par défaut, de la plus récente à la plus ancienne ; son état est retenu |
| EDI-21 | P1 | Redimensionner l’image | Unité au choix (px, %, cm, mm, pouces), largeur et hauteur, proportions gardées ou non | ✅ | Les annotations suivent ; l’original part à la corbeille ; 16000 px par côté au plus |

## Sortie et partage (`OUT`)

| ID | Prio | Exigence | Critère d'acceptation | État | Remarque |
|---|---|---|---|---|---|
| OUT-01 | P0 | Copier l'image aplatie | Collable dans un navigateur, une messagerie, une suite bureautique | ✅ |  |
| OUT-02 | P0 | Exporter en PNG, JPEG, WebP | Qualité réglable pour les formats avec perte | 🟡 | PNG, JPEG, WebP ; qualité non réglable (JPEG à 92) |
| OUT-03 | P0 | Enregistrer le projet | Rouvrir restaure des objets modifiables | 🟡 | Annotations enregistrées et modifiables à la réouverture ; pas de fichier `.snapscreen` |
| OUT-04 | P0 | Nom de fichier automatique | Modèle configurable : date, heure, compteur | 🟡 | Nom donné à la capture, sinon date et heure ; modèle non configurable ; jamais d’écrasement |
| OUT-05 | P0 | Glisser-déposer depuis l'éditeur | Déposer l'image dans le Finder, l'Explorateur ou une messagerie | 🟡 | Bouton « Glisser » de l’éditeur, macOS seulement |
| OUT-06 | P1 | Export PDF | Une image par page | ⬜ |  |
| OUT-07 | P2 | Destinations externes | Commande personnalisée lancée avec le fichier en argument | ⬜ |  |

## Bibliothèque (`BIB`)

| ID | Prio | Exigence | Critère d'acceptation | État | Remarque |
|---|---|---|---|---|---|
| BIB-01 | P0 | Historique automatique | Toute capture est conservée, même sans export | ✅ |  |
| BIB-02 | P0 | Bandeau de vignettes dans l'éditeur | Ouvrir, supprimer, afficher dans le dossier | 🟡 | Fenêtre bibliothèque séparée (ouvrir, corbeille, Finder) à la place du bandeau ; bouton de retour dans l’éditeur |
| BIB-03 | P0 | Rétention | Durée et taille maximales configurables ; les favoris sont épargnés | ⬜ | Aucune rétention : rien n’est supprimé automatiquement |
| BIB-04 | P1 | Étiquettes, favoris, recherche | Par nom, date, étiquette, application source si connue | ✅ | Recherche, filtres, étiquettes, description, favoris |
| BIB-05 | P1 | Recherche dans le texte des images | S'appuie sur l'OCR | ⬜ |  |
| BIB-06 | P1 | Classement par dossiers et sous-dossiers | Créer, renommer, supprimer ; supprimer un dossier ne supprime aucune capture | ✅ | Dossiers et sous-dossiers, glisser-déposer |
| BIB-07 | P1 | Import d’images externes | Par bouton ou glisser-déposer ; l’image s’annote comme une capture | ✅ | Import d’images externes (PNG, JPEG, WebP, GIF, BMP, TIFF) |

## Texte (`OCR`)

| ID | Prio | Exigence | Critère d'acceptation | État | Remarque |
|---|---|---|---|---|---|
| OCR-01 | P1 | Extraire le texte d'une zone | Résultat modifiable et copiable, traitement hors ligne | ✅ | Bouton « Texte » de l’éditeur : zone tracée ou image entière ; Vision, français et anglais ; macOS seulement |
| OCR-02 | P2 | Floutage automatique | E-mails, numéros, clés repérés ; chaque masque est proposé puis validé | ⬜ |  |

## Vidéo (`VID`) — P2

| ID | Exigence | État | Remarque |
|---|---|---|---|
| VID-01 | Enregistrer une zone, une fenêtre ou un écran, avec pause et reprise | ⬜ |  |
| VID-02 | Micro et son système | ⬜ |  |
| VID-03 | Export MP4 (H.264) avec les encodeurs du système | ⬜ |  |
| VID-04 | Export GIF avec réglage des images par seconde et de la largeur | ⬜ |  |
| VID-05 | Découpe du début, de la fin et d'un segment | ⬜ |  |

## Application (`APP`)

| ID | Prio | Exigence | État | Remarque |
|---|---|---|---|---|
| APP-01 | P0 | Icône de barre système avec menu de capture ; instance unique | ✅ | Instance unique dans l’application installée : la relancer ouvre la bibliothèque |
| APP-02 | P0 | Raccourcis globaux configurables, conflits signalés | ✅ | Réglables dans les Réglages ; doublons refusés ; refus du système signalé, mais macOS ne prévient pas toujours qu’une autre application utilise la combinaison |
| APP-03 | P0 | Lancement à l'ouverture de session, désactivable | 🟡 | Case dans les Réglages (agent de lancement) ; inscription non vérifiée sur l’application installée |
| APP-04 | P0 | Assistant de premier lancement : permissions et raccourcis | ✅ | Fenêtre d’accueil au premier lancement, et tant que l’enregistrement de l’écran manque : autorisations, relance, raccourcis |
| APP-05 | P0 | Français et anglais | 🟡 | Français seul |
| APP-06 | P0 | Thème clair, sombre ou système | 🟡 | Pas de réglage : bibliothèque selon le système, éditeur sombre, barre claire |
| APP-07 | P1 | Mises à jour signées, désactivables | 🟡 | Signées, désactivables, au lancement et à la demande ; installation d’une mise à jour non vérifiée |
