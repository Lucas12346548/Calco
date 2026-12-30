![Calco, calcule vite, reste léger](images/banniere.png)

# Calco

<p align="center"><b>Une calculatrice Windows libre, belle et très légère. Elle utilise environ 1,4 Mo de RAM.</b></p>

<p align="center">
<a href="https://github.com/Lucas12346548/Calco/releases/latest"><img src="https://img.shields.io/github/v/release/Lucas12346548/Calco?label=version&color=ff9150&cacheSeconds=300" alt="Dernière version"></a>
<a href="https://github.com/Lucas12346548/Calco/releases"><img src="https://img.shields.io/github/downloads/Lucas12346548/Calco/total?label=t%C3%A9l%C3%A9chargements&color=ff9150&cacheSeconds=300" alt="Nombre de téléchargements"></a>
<img src="https://img.shields.io/badge/Windows-10%20et%2011%2C%2064%20bits-ff9150" alt="Windows 10 et 11, 64 bits">
<a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-ff9150" alt="Licence MIT"></a>
</p>

<p align="center"><a href="https://github.com/Lucas12346548/Calco/releases/latest"><img src="https://img.shields.io/badge/T%C3%A9l%C3%A9charger%20pour%20Windows-ff9150?style=for-the-badge" height="46" alt="Télécharger pour Windows"></a></p>

<p align="center"><a href="#installer">Installer</a> · <a href="#calculer">Calculer</a> · <a href="#convertir">Convertir</a> · <a href="#tva-et-remises">TVA et remises</a> · <a href="#fenêtre">Fenêtre</a> · <a href="#raccourcis">Raccourcis</a> · <a href="#mise-à-jour">Mise à jour</a> · <a href="#mémoire">Mémoire</a> · <a href="#questions">Questions</a></p>

<p align="center"><img src="images/demo.gif" width="340" alt="Calco calcule un prix, enlève 10 % et ouvre l'historique"></p>

Tape ton calcul, le résultat s'affiche avant même d'appuyer sur `=`. Aucun compte, aucune publicité, aucune télémétrie.

## Télécharger

**[Télécharger Calco, dernière version](https://github.com/Lucas12346548/Calco/releases/latest)**

Windows 10 ou 11, 64 bits. La version est écrite dans le nom du fichier.

| Fichier | Pour qui |
| --- | --- |
| `Calco-X.X.X-Installateur.exe` | pour l'installer, avec la mise à jour automatique |
| `Calco-X.X.X-sans-installation.exe` | marche tout seul, sans mise à jour automatique |

## Ce que fait Calco

1. Résultat en direct pendant la frappe.
2. Priorités et parenthèses, avec tout le calcul à l'écran.
3. Racine, carré, puissance, pi et pourcentages, plus douze fonctions scientifiques.
4. Convertisseur : douze monnaies et huit types d'unités.
5. TVA et remises : prix HT, TTC, et prix en solde.
6. Calcul d'heures : 2h45 + 1h30 donne 4h15.
7. Correction au milieu du calcul, sélection à la souris, annuler et refaire.
8. Calcul décimal exact : 0,1 + 0,2 donne 0,3.
9. Historique des 50 derniers calculs, gardé après la fermeture.
10. Dix huit thèmes, sombres et clairs, avec l'option Suivre Windows.
11. Fenêtre adaptable : n'importe quelle forme, plein écran ou moitié d'écran. Elle se rouvre au même endroit et peut rester au dessus des autres.
12. Copier et coller un calcul entier.
13. Une aide dans les paramètres, et le nom de chaque bouton sous la souris.
14. Un programme de moins de 1 Mo écrit en Rust, sans Electron ni navigateur intégré.

![Calco pendant la frappe, après le résultat, avec l'historique et avec les paramètres](images/ecrans.png)

## Installer

<img src="images/installateur.png" width="640" alt="L'installateur de Calco">

1. Lance le fichier `Installateur.exe` et clique sur "Installer".
2. Le programme n'est pas signé. Si Windows affiche "Windows a protégé votre ordinateur", vérifie que le fichier vient de cette page, clique sur "Informations complémentaires" puis "Exécuter quand même".

Calco s'installe dans ton compte, sans droits administrateur et sans Internet. Le lien Options permet de choisir le dossier.

Pour vérifier le fichier, compare le résultat de `Get-FileHash` avec l'empreinte SHA-256 écrite en bas des nouveautés de la version.

**Désinstaller** : Paramètres de Windows, Applications, Calco. La fenêtre te demande si tu veux aussi effacer tes réglages.

**Sans fenêtre** : `/S` installe en silence, `/S /D "C:\Mon dossier"` choisit le dossier.

## Calculer

| Tu tapes | Tu obtiens |
| --- | --- |
| `2 + 3 × 4` | 14, la multiplication passe avant |
| `200 + 10 %` | 220, comme sur une calculatrice de bureau |
| `200 × 10 %` | 20 |
| `√ 144` | 12 |
| `2 ^ 10` | 1 024 |
| `(12 + 8) × 3` | 60 |

La touche `( )` ouvre ou ferme la parenthèse selon le calcul. Une parenthèse oubliée à la fin se ferme toute seule.

**Corriger** : clique sur le chiffre à changer, ou utilise les flèches gauche et droite. Pour effacer une partie, passe la souris dessus en gardant le clic, puis appuie sur Retour arrière. Si tu tapes, la sélection est remplacée. Un double clic prend un nombre entier. Ctrl + Z annule. Après la touche C, un bouton Annuler rend le calcul. Après `=`, clique sur le petit calcul au dessus du résultat pour le reprendre.

**Fonctions scientifiques** : la touche `f(x)` les montre. Appuie sur sin, tape 30, le résultat est 0,5. La touche Deg passe les angles en radians.

Clique sur le résultat pour le copier. Clique sur une ligne de l'historique pour reprendre son résultat. L'historique garde les 50 derniers calculs, même après la fermeture. Le bouton Effacer les supprime tous. Pour qu'il s'efface à chaque fermeture, coupe "Garder l'historique" dans les paramètres.

## Convertir

![Le convertisseur, les fonctions scientifiques et l'aide](images/fonctions.png)

1. Clique sur les deux flèches en haut, ou appuie sur C.
2. Choisis le type en haut à gauche : argent, TVA, remise, heures, longueur, poids, température, données, temps, vitesse, surface ou volume.
3. Tape ton nombre, ou un calcul entier. Le résultat arrive tout seul.

Clique sur une unité pour la changer. Les flèches à droite échangent les deux.

Les taux de change sont ceux de la [Banque centrale européenne](https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/index.en.html). Elle les publie une fois par jour ouvré, à titre d'information : ta banque applique le sien. Calco affiche leur date et garde les derniers pour marcher sans Internet.

## TVA et remises

<img src="images/prix.png" width="960" alt="TVA, choix du taux et remise dans Calco">

Ouvre le convertisseur avec les deux flèches, puis choisis TVA ou Remise.

| Tu veux | Fais |
| --- | --- |
| le prix TTC | choisis TVA, tape le prix HT |
| le prix HT | clique sur HT, il devient TTC, puis tape ton prix |
| un autre taux | clique sur le bouton du bas |
| le prix en solde | choisis Remise, tape le prix, choisis le pourcentage en bas |
| le prix avant la remise | clique sur Avant, puis tape le prix en solde |

Le montant de la TVA ou de la remise est écrit en haut. Les taux sont ceux de France, de Corse, des Antilles et de La Réunion, de Belgique, du Luxembourg et de Suisse, relevés en décembre 2026. Vérifie le taux de ton produit avant une facture. Pour un pourcentage absent, tape `80 − 37 %` dans la calculatrice.

## Calculer des heures

<img src="images/heures.png" width="640" alt="2h45 + 1h30 dans Calco, puis l'aide sur les heures">

1. Ouvre le convertisseur avec les deux flèches, puis choisis Heures.
2. Tape 2, la touche `h`, puis 45. La touche `h` prend la place de la virgule. Au clavier, H marche aussi.
3. Continue ton calcul. Le résultat arrive tout seul.

| Tu tapes | Résultat |
| --- | --- |
| `2h45 + 1h30` | 4h15 |
| `17h30 − 9h` | 8h30 |
| `7h30 × 5` | 37h30 |
| `0h45 + 0h30` | 1h15 |

Un nombre seul compte en heures : pour 30 minutes, tape `0h30`. Appuie une deuxième fois sur `h` pour les secondes : `1h30m20`. L'unité du bas donne aussi le résultat en heures à virgule, en minutes ou en secondes.

## Fenêtre

![Calco en plein écran, en hauteur, à sa taille de base et en tout petit](images/fenetre.png)

Tire un bord ou un coin, dans la forme que tu veux. Les touches, l'écran et les panneaux se replacent tout seuls, sur n'importe quel écran.

| Tu veux | Fais |
| --- | --- |
| le plein écran | clique sur le carré en haut à droite, fais un double clic sur le haut, ou F11 |
| la moitié de l'écran | tire le haut de la fenêtre contre un bord, ou Windows + flèche |
| grossir ou rapetisser | Ctrl + molette |
| la taille de base | Ctrl + 0 |
| déplacer | tire le haut de la fenêtre |

Dans une fenêtre large, l'historique reste ouvert à droite. Les paramètres et les thèmes s'ouvrent au même endroit, et le clavier marche toujours. Calco se rouvre à la même place, avec la même forme.

## Paramètres

Clique sur l'engrenage à côté de l'épingle, ou appuie sur S. Échap ferme le panneau.

1. Comment utiliser Calco : toutes les explications.
2. Thème.
3. Suivre Windows : un thème le jour, un autre la nuit.
4. Animations.
5. Taille de la fenêtre.
6. Garder l'historique après la fermeture.
7. Touche Calculatrice : la touche du clavier ouvre Calco à la place de la calculatrice de Windows. Si Calco est déjà ouvert, elle le ramène devant. Coupée au départ.
8. Remplacer celle de Windows : quand tu ouvres la calculatrice de Windows, Calco vient à sa place. Coupé au départ, [voir plus bas](#remplacer-celle-de-windows).
9. Mises à jour : version installée, dernière version, dernière vérification et nouveautés.

## Remplacer celle de Windows

Active « Remplacer celle de Windows » dans Paramètres, partie Utilisation. Ensuite, le menu Démarrer, un raccourci, `calc` ou la touche du clavier ouvrent Calco.

| Calculatrice | Où elle se trouve |
| --- | --- |
| La récente, du Store | Windows 10 et 11 |
| L'ancienne, `win32calc.exe` | Windows 10 et 11 LTSC, Windows Server |
| L'ancienne remise, `calc1.exe` ou un autre nom | Windows 10 et 11, avec un programme comme Old Calculator |

Une copie invisible de Calco démarre avec ta session et attend. Windows la réveille seulement quand une fenêtre passe devant. Elle ferme la calculatrice de Windows puis ouvre Calco. Elle ne change rien dans Windows et ne demande pas les droits administrateur. Coupe le réglage, et elle s'arrête. Une calculatrice lancée en administrateur reste ouverte.

## Thèmes

![Les dix huit thèmes de Calco](images/themes.png)

Pétrole, Nuit, Cerise, Maquis, Charbon, Sable, Givre, Lilas, Noir OLED, Blanc pur, Nord, Sakura, Forêt, Océan, Coucher de soleil, Violet néon, Rétro LCD et Café.

Clique sur le rond en haut à gauche, ou appuie sur T. Calco garde ton choix. Avec Suivre Windows, il prend ton dernier thème clair le jour et ton dernier thème sombre la nuit.

## Raccourcis

| Touche | Effet |
| --- | --- |
| Entrée ou `=` | calculer |
| Échap | fermer ce qui est ouvert, puis tout effacer |
| Suppr | effacer après le curseur, ou tout si le curseur est à la fin |
| Flèches gauche et droite, Début, Fin | déplacer le curseur |
| Maj + flèches, Début, Fin | sélectionner |
| Ctrl + A | tout sélectionner |
| Ctrl + X | couper la sélection |
| Ctrl + Z, Ctrl + Y | annuler, refaire |
| Retour arrière | effacer le dernier caractère |
| F9 | changer le signe |
| R | racine |
| P | pi |
| `^` puis un chiffre | puissance |
| `!` | factorielle |
| C | convertir |
| F | fonctions scientifiques |
| H | historique |
| T | thèmes |
| S | paramètres |
| F1 | aide |
| Ctrl + molette, Ctrl + `+`, Ctrl + `-` | changer la taille |
| Ctrl + 0 | taille de base |
| F11 | plein écran, puis retour |
| Ctrl + C | copier le résultat, ou la sélection |
| Ctrl + V | coller un calcul |

Le point et la virgule marchent tous les deux. Pendant un calcul d'heures, H écrit `h` : l'historique s'ouvre avec son bouton.

## Mise à jour

<img src="images/mise-a-jour.png" width="300" alt="Les nouveautés d'une version dans les paramètres de Calco">

Calco cherche une nouvelle version une fois, à l'ouverture. Un bouton apparaît en haut de la fenêtre. Clique dessus : Calco télécharge l'installateur depuis GitHub en HTTPS, contrôle son empreinte SHA-256, se met à jour et se rouvre avec ton historique.

Les nouveautés, le bouton "Vérifier maintenant" et l'interrupteur "Mises à jour automatiques" sont dans les paramètres. Sans Internet, Calco affiche un court message et continue de marcher.

Rien ne s'installe sans ton clic.

## Notes de version

<img src="images/nouveautes.png" width="640" alt="La fenêtre Quoi de neuf et l'historique des mises à jour">

Après une mise à jour, une petite fenêtre montre ce qui a changé. Elle s'affiche une seule fois par version. Toutes les versions se relisent dans les paramètres, ligne "Historique des mises à jour", même sans Internet.

## Mémoire

Calco 1.8.0, chiffre du Gestionnaire des tâches, sur le Windows Server 2025 de GitHub à 100 % :

| | RAM |
| --- | --- |
| Au repos, après 40 calculs | 1,3 Mo |
| Convertisseur ou fonctions scientifiques ouverts | 1,3 Mo |
| Plein écran, au repos | 1,5 Mo |
| Aide ouverte | 1,4 Mo |
| Pendant l'ouverture d'un panneau, un instant | 2 Mo |

En plein écran, Calco se dessine par bandes de 64 lignes. Il n'a jamais besoin de toute l'image en mémoire. Une grande fenêtre qui n'est pas en plein écran demande une image plus grande pendant les animations, puis la rend.

Mesures de la version 1.3.0 sur le Windows Server 2025 de GitHub, écran à 100 %, quatre coeurs, animations actives.

| | 1.2.0 | 1.3.0 |
| --- | --- | --- |
| Processeur au repos, 60 s | 0 ms | 0 ms |
| Souris qui balaie les touches, 10 s | 1625 ms | 266 ms |
| 40 calculs au clavier | 2156 ms | 875 ms |
| Fenêtre réduite, touches envoyées | 203 ms | 0 ms |
| Mémoire privée au repos | 2,37 Mo | 1,62 Mo |
| RAM du Gestionnaire des tâches au repos | 0,1 Mo, vidée de force | 1,21 Mo |
| RAM du Gestionnaire juste après 40 calculs | 1,40 Mo | 1,93 Mo |

La 1.2.0 demandait à Windows de vider sa mémoire. Le chiffre était bas, mais la mémoire revenait au premier clic. La 1.3.0 ne le fait plus : 1,21 Mo est sa vraie place. Une fenêtre Windows vide, sans rien dedans, prend déjà 1,16 Mo sur cette machine.

Calco dort tant que tu ne touches à rien : aucun minuteur ne tourne. Quand une touche bouge, il redessine cette touche, pas la fenêtre. Fenêtre réduite, il ne dessine rien.

La recherche de mise à jour tourne dans un petit programme à part, qui se ferme tout de suite.

Avant chaque publication, GitHub installe Calco sur un vrai Windows, lance 40 calculs et mesure la RAM avec le même chiffre que le Gestionnaire des tâches. Il ouvre aussi chaque écran, convertisseur et aide compris, et essaie douze formes de fenêtre, le plein écran et plusieurs définitions d'écran. Si Calco dépasse 2 Mo, la version n'est pas publiée. Les mesures sont dans l'[onglet Actions](https://github.com/Lucas12346548/Calco/actions/workflows/publier.yml).

## Antivirus

Calco est récent et pas signé. Un antivirus, Windows Defender compris, peut donc le signaler par erreur. Le code est public : tu peux le lire et le compiler toi même.

## Vie privée

1. Tes calculs restent sur ton PC. Les 50 derniers sont écrits dans le fichier `%LOCALAPPDATA%\Calco\historique.txt`. Effacer l'historique supprime ce fichier. Avec "Garder l'historique" coupé, il existe seulement le temps d'une mise à jour. Calco garde aussi tes réglages, la place de sa fenêtre et la date de sa dernière recherche de mise à jour.
2. Calco n'envoie aucune statistique.
3. Calco contacte GitHub, pour les mises à jour, et la Banque centrale européenne, seulement quand tu ouvres la conversion d'argent. Ton montant reste sur ton PC. La version sans installation ne contacte personne et n'a pas les taux de change.

## Questions

**Comment ne jamais aller sur Internet ?**
Coupe "Mises à jour automatiques" dans les paramètres et laisse la conversion d'argent fermée, ou prends la version `sans-installation.exe`.

**Pourquoi mon résultat contient un E ?**
C'est l'écriture des très grands ou très petits nombres. `1,5E20` veut dire 1,5 × 10 puissance 20.

**J'ai trouvé un bug.**
[Ouvre un ticket](https://github.com/Lucas12346548/Calco/issues) avec ta version de Windows, celle de Calco et le calcul qui pose problème.

## Compiler

Sous Windows, installe [Rust](https://rustup.rs) et Visual Studio Build Tools avec "Développement Desktop en C++", puis :

```powershell
./compiler.ps1
```

Les fichiers arrivent dans `dist`. Pour le programme seul, `cargo build --release` suffit. Les tests se lancent avec `cargo test --lib`.

## Publier une version

1. Change le numéro dans `Cargo.toml` et `installateur/Cargo.toml`, puis lance `cargo check` dans les deux dossiers pour mettre à jour les fichiers `Cargo.lock`.
2. Note les changements dans `CHANGEMENTS.md`, sous `## Version X`, rangés par catégorie. Calco, la page de la version et Discord lisent ce fichier. Un test refuse une note mal écrite ou absente.
3. Envoie les changements sur la branche `main`.

GitHub compile, essaie chaque fonction, l'installation, la RAM et la mise à jour sur Windows, publie la version, puis l'annonce sur Discord. Si un essai échoue, rien ne sort. Une version déjà publiée n'est pas remplacée.

L'annonce utilise le secret `DISCORD_WEBHOOK` et la variable `DISCORD_ID` du dépôt.

## Dossiers du dépôt

| Dossier | Contenu |
| --- | --- |
| `src` | la calculatrice et son programme de mise à jour |
| `installateur` | l'installateur et le désinstallateur, en Rust |
| `assets` | l'icône, la police et le manifeste |
| `images` | la bannière, le logo et les captures de cette page |
| `essais` | les essais et les mesures lancés sur Windows |
| `examples` | les captures et la démo, dessinées par le vrai code de Calco |

## Licence

[MIT](LICENSE) pour le code. Les polices sont sous licence SIL OFL : [Rubik](assets/RUBIK-LICENSE.txt) et [Figtree](installateur/polices/LICENCE-Figtree.txt).
