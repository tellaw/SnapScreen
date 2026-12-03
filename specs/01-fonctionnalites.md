# 01 — Exigences fonctionnelles

## Capture (`CAP`)

| ID | Prio | Exigence | Critère d'acceptation |
|---|---|---|---|
| CAP-01 | P0 | Capture d'une zone rectangulaire | L'écran est figé, la sélection se trace à la souris, les dimensions s'affichent, `Échap` annule |
| CAP-02 | P0 | Ajustement au pixel | Loupe près du curseur ; flèches = 1 px, `Maj`+flèches = 10 px |
| CAP-03 | P0 | Capture d'une fenêtre | La fenêtre survolée est surlignée ; un clic la capture |
| CAP-04 | P0 | Capture d'un écran ou de tous les écrans | Résolution physique conservée, y compris avec des échelles différentes |
| CAP-05 | P0 | Retardateur 3, 5 ou 10 s | Décompte visible, absent de l'image, annulable |
| CAP-06 | P0 | Option « inclure le curseur » | Activable dans les réglages |
| CAP-07 | P0 | Répéter la dernière capture | Même mode et même zone |
| CAP-08 | P0 | Action après capture | Au choix : ouvrir l'éditeur, copier, enregistrer (cumulables) |
| CAP-09 | P1 | Préréglages | Mode + délai + curseur + action + raccourci, enregistrés sous un nom |
| CAP-10 | P1 | Capture avec défilement | Défilement manuel par l'utilisateur, assemblage vertical automatique, aperçu avant validation |
| CAP-11 | P2 | Défilement automatique | Avec la permission Accessibilité sur macOS |
| CAP-12 | P1 | Ligne de commande | `snapscreen capture <region\|window\|screen> [--delay N] [--output F]` pilote l'instance en cours |

L'interface de SnapScreen n'apparaît jamais dans les images capturées.

## Éditeur (`EDI`)

| ID | Prio | Exigence | Critère d'acceptation |
|---|---|---|---|
| EDI-01 | P0 | Sélection, déplacement, redimensionnement, rotation des objets | Sélection multiple avec `Maj` |
| EDI-02 | P0 | Flèche et ligne | Couleur, épaisseur, têtes ; extrémités déplaçables |
| EDI-03 | P0 | Rectangle, ellipse | Contour et remplissage réglables, `Maj` contraint les proportions |
| EDI-04 | P0 | Texte | Édition en place, police, taille, couleur, fond, accents et saisie IME |
| EDI-05 | P0 | Surligneur et crayon | Le surligneur ne masque pas le texte en dessous |
| EDI-06 | P0 | Flou et pixellisation | L'export ne contient plus les pixels d'origine (voir SEC-03) |
| EDI-07 | P0 | Étapes numérotées | Numéro incrémenté à chaque clic, renumérotation après suppression |
| EDI-08 | P0 | Recadrage et redimensionnement | Recadrage réversible ; redimensionnement en px ou % |
| EDI-09 | P0 | Annuler / rétablir | Au moins 100 niveaux par document |
| EDI-10 | P0 | Zoom et panoramique | 10 % à 800 %, « ajuster à la fenêtre » |
| EDI-11 | P0 | Ordre, duplication, copier-coller d'objets | Y compris coller une image externe comme objet |
| EDI-12 | P0 | Styles mémorisés | Chaque outil retrouve son dernier style |
| EDI-13 | P1 | Bulles, tampons | Tampons fournis + import PNG/SVG |
| EDI-14 | P1 | Loupe et projecteur | Agrandir une partie ; assombrir le reste |
| EDI-15 | P1 | Effets d'image | Bordure, ombre, coins arrondis, bord déchiré, filigrane |
| EDI-16 | P1 | Styles favoris | Enregistrer, nommer, appliquer en un clic |
| EDI-17 | P1 | Découpe de bande | Supprimer une bande horizontale ou verticale et recoller |
| EDI-18 | P2 | Combiner des images, modèles | Plusieurs captures sur un même canvas |

## Sortie et partage (`OUT`)

| ID | Prio | Exigence | Critère d'acceptation |
|---|---|---|---|
| OUT-01 | P0 | Copier l'image aplatie | Collable dans un navigateur, une messagerie, une suite bureautique |
| OUT-02 | P0 | Exporter en PNG, JPEG, WebP | Qualité réglable pour les formats avec perte |
| OUT-03 | P0 | Enregistrer le projet | Rouvrir restaure des objets modifiables |
| OUT-04 | P0 | Nom de fichier automatique | Modèle configurable : date, heure, compteur |
| OUT-05 | P0 | Glisser-déposer depuis l'éditeur | Déposer l'image dans le Finder, l'Explorateur ou une messagerie |
| OUT-06 | P1 | Export PDF | Une image par page |
| OUT-07 | P2 | Destinations externes | Commande personnalisée lancée avec le fichier en argument |

## Bibliothèque (`BIB`)

| ID | Prio | Exigence | Critère d'acceptation |
|---|---|---|---|
| BIB-01 | P0 | Historique automatique | Toute capture est conservée, même sans export |
| BIB-02 | P0 | Bandeau de vignettes dans l'éditeur | Ouvrir, supprimer, afficher dans le dossier |
| BIB-03 | P0 | Rétention | Durée et taille maximales configurables ; les favoris sont épargnés |
| BIB-04 | P1 | Étiquettes, favoris, recherche | Par nom, date, étiquette, application source si connue |
| BIB-05 | P1 | Recherche dans le texte des images | S'appuie sur l'OCR |

## Texte (`OCR`)

| ID | Prio | Exigence | Critère d'acceptation |
|---|---|---|---|
| OCR-01 | P1 | Extraire le texte d'une zone | Résultat modifiable et copiable, traitement hors ligne |
| OCR-02 | P2 | Floutage automatique | E-mails, numéros, clés repérés ; chaque masque est proposé puis validé |

## Vidéo (`VID`) — P2

| ID | Exigence |
|---|---|
| VID-01 | Enregistrer une zone, une fenêtre ou un écran, avec pause et reprise |
| VID-02 | Micro et son système |
| VID-03 | Export MP4 (H.264) avec les encodeurs du système |
| VID-04 | Export GIF avec réglage des images par seconde et de la largeur |
| VID-05 | Découpe du début, de la fin et d'un segment |

## Application (`APP`)

| ID | Prio | Exigence |
|---|---|---|
| APP-01 | P0 | Icône de barre système avec menu de capture ; instance unique |
| APP-02 | P0 | Raccourcis globaux configurables, conflits signalés |
| APP-03 | P0 | Lancement à l'ouverture de session, désactivable |
| APP-04 | P0 | Assistant de premier lancement : permissions et raccourcis |
| APP-05 | P0 | Français et anglais |
| APP-06 | P0 | Thème clair, sombre ou système |
| APP-07 | P1 | Mises à jour signées, désactivables |
