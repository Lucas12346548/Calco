# Changements

Toutes les notes de version sont ici. Calco, GitHub et Discord lisent ce fichier.

Pour ajouter une version, écris une partie `## Version X` en haut de la liste. Range chaque changement sous une de ces catégories : `### ✨ Nouveautés`, `### 🔧 Améliorations`, `### 🐛 Corrections de bugs`, `### ⚡ Performances`, `### 🎨 Interface`. Une ligne par changement : `- **Titre** : explication.`

## Version 1.8.0

### ✨ Nouveautés
- **Remplacer celle de Windows** : quand tu ouvres la calculatrice de Windows, Calco vient à sa place. À activer dans Paramètres, partie Utilisation.
- **Toutes les versions** : la récente de Windows 10 et 11, l'ancienne de Windows 7, et l'ancienne remise sur Windows 10 ou 11.

### 🔧 Améliorations
- **Aide complétée** : elle explique ce réglage. F1 l'ouvre.

## Version 1.7.0

### ✨ Nouveautés
- **TVA** : clique sur les deux flèches, choisis TVA et tape un prix HT. Calco donne le prix TTC et le montant de la TVA. Un clic sur HT part du prix TTC.
- **Taux tout prêts** : France, Corse, Antilles et Réunion, Belgique, Luxembourg et Suisse.
- **Remise** : tape un prix, choisis le pourcentage. Chaque pourcentage montre déjà le prix obtenu. Un clic sur Avant retrouve le prix normal.
- **Sélection** : passe la souris sur une partie du calcul, puis efface la ou remplace la. Double clic pour un nombre, Ctrl + A pour tout, Ctrl + X pour couper.

### 🔧 Améliorations
- **Choix mieux rangé** : Argent, TVA, Remise et Heures passent en premier dans la liste.
- **Aide complétée** : elle explique la TVA et les remises. F1 l'ouvre.

## Version 1.6.0

### ✨ Nouveautés
- **Fenêtre adaptable** : tire un bord ou un coin dans la forme que tu veux. Les touches, l'écran et les panneaux se replacent tout seuls.
- **Plein écran** : clique sur le carré en haut à droite, fais un double clic sur le haut de la fenêtre, ou appuie sur F11.
- **Historique à côté** : dans une fenêtre large, il reste ouvert à droite du clavier. Les paramètres et les thèmes s'y ouvrent aussi.
- **Sur un côté de l'écran** : tire Calco contre un bord, ou utilise la touche Windows et une flèche. Il prend la moitié de l'écran.

### 🔧 Améliorations
- **Forme gardée** : Calco se rouvre avec la même largeur, la même hauteur, et en plein écran s'il y était.
- **Changement d'écran** : si la définition de l'écran change, Calco reste entier et visible.
- **Aide complétée** : elle explique la fenêtre et le plein écran. F1 l'ouvre.

### 🐛 Corrections de bugs
- **Bas de l'aide** : une ligne de texte dépassait un peu sous la liste.

## Version 1.5.0

### ✨ Nouveautés
- **Calcul d'heures** : dans le convertisseur, choisis Heures. 2h45 + 1h30 donne 4h15. La touche h prend la place de la virgule.
- **Historique gardé** : tes 50 derniers calculs reviennent quand tu rouvres Calco. Un interrupteur dans les paramètres coupe ça.
- **Taille de la fenêtre** : tire un bord ou un coin, ou garde Ctrl et tourne la molette. Les paramètres ont aussi deux boutons.
- **Place de la fenêtre** : Calco se rouvre là où tu l'as laissé, à la même taille.

### 🔧 Améliorations
- **Aide complétée** : elle explique les heures pas à pas, la fenêtre et l'historique. F1 l'ouvre.
- **Collage d'heures** : dans Heures, tu peux coller 2h45, 2:45 ou 45 min.
- **Deux fenêtres** : une deuxième fenêtre de Calco s'ouvre un peu à côté de la première.

## Version 1.4.0

### ✨ Nouveautés
- **Convertisseur** : argent, longueurs, poids, températures, données, temps, vitesses, surfaces et volumes. Tape un nombre, le résultat arrive tout seul.
- **Euro, dollar et dix autres monnaies** : les taux viennent de la Banque centrale européenne. Sans Internet, Calco garde les derniers.
- **Fonctions scientifiques** : la touche f(x) montre sin, cos, tan, ln, log, factorielle et 1/x, en degrés ou en radians.
- **Corriger au milieu** : clique dans le calcul, ou utilise les flèches, pour changer un chiffre sans tout effacer.
- **Annuler** : Ctrl + Z revient en arrière, Ctrl + Y refait. Après la touche C, un bouton Annuler rend le calcul.
- **Touche Calculatrice du clavier** : elle peut ouvrir Calco. À activer dans les paramètres.
- **Aide** : les paramètres expliquent comment utiliser chaque fonction. F1 l'ouvre aussi.
- **Notes de mise à jour** : après une mise à jour, une petite fenêtre montre ce qui a changé, une seule fois. L'historique est dans les paramètres.

### 🔧 Améliorations
- **Nom des boutons** : garde la souris sur un bouton du haut pour lire son nom et sa touche.
- **Reprendre un calcul** : clique sur le petit calcul au dessus du résultat pour le modifier.
- **Défilement au clavier** : les flèches haut et bas, Page précédente, Page suivante, Début et Fin font défiler les panneaux.
- **Collage plus sûr** : Calco lit les milliers à la française et à l'anglaise, et ignore le texte autour du nombre.

### 🐛 Corrections de bugs
- **Copie d'un calcul impossible** : Calco copiait 0. Il montre maintenant l'erreur et garde ton presse papiers.
- **Collage des très grands nombres** : 1,5E21 perdait son exposant et donnait un faux nombre.
- **Collage d'une monnaie** : coller 100 EUR ajoutait une racine.
- **Collage d'un nombre négatif** : après un résultat, il était soustrait au lieu de le remplacer.
- **Puissances très petites** : 10^−400 affichait « Nombre trop grand ». Le résultat est 0.

## Version 1.3.0

### ✨ Nouveautés
- **Installateur maison** : dessiné et écrit pour Calco, il s'ouvre et installe en moins d'une seconde.
- **Paramètres** : le bouton à côté de l'épingle, ou la touche S, règle le thème, les animations et les mises à jour.
- **Suivre Windows** : Calco passe du clair au sombre avec Windows.

### 🔧 Améliorations
- **Mise à jour plus claire** : les nouveautés et la progression du téléchargement s'affichent dans Calco.
- **Historique gardé** : tes calculs restent là pendant une mise à jour.

### ⚡ Performances
- **Moins de processeur** : Calco redessine seulement ce qui change et dort le reste du temps.
- **Moins de mémoire privée** : Calco en prend moins, sans forcer Windows à la vider.

### 🎨 Interface
- **Dix nouveaux thèmes** : Noir OLED, Blanc pur, Nord, Sakura, Forêt, Océan, Coucher de soleil, Violet néon, Rétro LCD et Café.

## Version 1.2.0

### 🔧 Améliorations
- **Nouvel installateur** : il marche toujours sans droits administrateur.
- **Outils de Microsoft** : Calco est compilé avec eux, et chaque programme a une fiche d'identité complète.

### 🎨 Interface
- **Huit thèmes** : Pétrole, Nuit, Cerise, Maquis, Charbon, Sable, Givre et Lilas. Le bouton est en haut à gauche, ou touche T.
- **Nouvelles animations** : ouverture du clavier, onde sur la touche cliquée, chiffres qui glissent, vague après le signe égal, secousse en cas d'erreur.
- **Réglage de Windows respecté** : si tu coupes les animations dans Windows, Calco les coupe aussi.

## Version 1.1.0

### ✨ Nouveautés
- **Première version publique** : une calculatrice Windows légère, sans Electron ni WebView.
- **Résultat en direct** : il s'affiche pendant que tu tapes.
- **Calculs complets** : priorités, parenthèses, pourcentages, racine, carré, puissance et pi.
- **Calcul décimal exact** : 0,1 + 0,2 donne 0,3.
- **Historique** : les 50 derniers calculs, à reprendre d'un clic.
- **Épingle** : elle garde Calco au dessus des autres fenêtres.
- **Tout au clavier** : copier, coller et tous les calculs.
- **Mise à jour automatique** : un bouton apparaît quand une nouvelle version est prête.
- **Installateur en un clic** : il marche sans droits administrateur.
