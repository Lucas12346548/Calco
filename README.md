![Calco, calcule vite, reste léger](images/banniere.png)

# Calco

<p align="center"><b>Une calculatrice Windows libre, belle et très légère. Elle utilise moins de 5 Mo de RAM.</b></p>

<p align="center">
<a href="https://github.com/Lucas12346548/Calco/releases/latest"><img src="https://img.shields.io/github/v/release/Lucas12346548/Calco?label=version&color=ff9150&cacheSeconds=300" alt="Dernière version"></a>
<a href="https://github.com/Lucas12346548/Calco/releases"><img src="https://img.shields.io/github/downloads/Lucas12346548/Calco/total?label=t%C3%A9l%C3%A9chargements&color=ff9150&cacheSeconds=300" alt="Nombre de téléchargements"></a>
<img src="https://img.shields.io/badge/Windows-10%20et%2011%2C%2064%20bits-ff9150" alt="Windows 10 et 11, 64 bits">
<a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-ff9150" alt="Licence MIT"></a>
</p>

<p align="center"><a href="https://github.com/Lucas12346548/Calco/releases/latest"><img src="https://img.shields.io/badge/T%C3%A9l%C3%A9charger%20pour%20Windows-ff9150?style=for-the-badge" height="46" alt="Télécharger pour Windows"></a></p>

<p align="center"><a href="#installer">Installer</a> · <a href="#calculer">Calculer</a> · <a href="#raccourcis">Raccourcis</a> · <a href="#mise-à-jour">Mise à jour</a> · <a href="#mémoire">Mémoire</a> · <a href="#questions">Questions</a></p>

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
3. Racine, carré, puissance, pi et pourcentages.
4. Calcul décimal exact : 0,1 + 0,2 donne 0,3.
5. Historique des 50 derniers calculs.
6. Huit thèmes, sombres et clairs.
7. Fenêtre épinglée au dessus des autres.
8. Copier et coller un calcul entier.
9. Un programme de moins de 1 Mo écrit en Rust, sans Electron ni navigateur intégré.

![Calco pendant la frappe, après le résultat et avec l'historique ouvert](images/ecrans.png)

## Installer

<img src="images/installateur.png" width="520" alt="L'installateur de Calco">

1. Lance le fichier `Installateur.exe` et clique sur "Installer".
2. Le programme n'est pas signé. Si Windows affiche "Windows a protégé votre ordinateur", vérifie que le fichier vient de cette page, clique sur "Informations complémentaires" puis "Exécuter quand même".

Calco s'installe dans ton compte, sans droits administrateur.

Pour vérifier le fichier, compare le résultat de `Get-FileHash` avec l'empreinte `sha256` affichée à côté du fichier sur la page de la version.

**Désinstaller** : Paramètres de Windows, Applications, Calco.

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

Clique sur le résultat pour le copier. Clique sur une ligne de l'historique pour reprendre son résultat. L'historique s'efface quand tu fermes Calco.

## Thèmes

![Les huit thèmes : Pétrole, Nuit, Cerise, Maquis, Charbon, Sable, Givre et Lilas](images/themes.png)

Clique sur le rond en haut à gauche, ou appuie sur T. Calco garde ton choix.

Pour couper les animations, coupe celles de Windows : Calco suit ce réglage.

## Raccourcis

| Touche | Effet |
| --- | --- |
| Entrée ou `=` | calculer |
| Échap ou Suppr | tout effacer |
| Retour arrière | effacer le dernier caractère |
| F9 | changer le signe |
| R | racine |
| P | pi |
| `^` puis un chiffre | puissance |
| H | historique |
| T | thèmes |
| Ctrl + C | copier le résultat |
| Ctrl + V | coller un calcul |

Le point et la virgule marchent tous les deux.

## Mise à jour

<img src="images/mise-a-jour.png" width="300" alt="Le bouton de mise à jour en haut de Calco">

Calco cherche une nouvelle version à l'ouverture, au plus une fois toutes les 6 heures. Un bouton orange apparaît en haut de la fenêtre. Clique dessus : Calco télécharge l'installateur, contrôle son empreinte SHA-256, se met à jour et se rouvre.

Rien ne s'installe sans ton clic.

## Mémoire

| Mesure de la version 1.1.0, Windows 64 bits, écran à 100 % | RAM |
| --- | --- |
| Pendant les calculs | 1,6 Mo |
| Au repos, fenêtre ouverte | 0,1 Mo |

Au repos, Calco n'utilise pas le processeur : 0 ms en 5 secondes.

Calco dessine lui même son interface, avec une police de 12 Ko. La recherche de mise à jour tourne dans un petit programme à part, qui se ferme tout de suite.

Avant chaque publication, GitHub installe Calco sur un vrai Windows, lance 40 calculs et mesure la RAM avec le même chiffre que le Gestionnaire des tâches. Si Calco dépasse 5 Mo, la version n'est pas publiée. Les mesures sont dans l'[onglet Actions](https://github.com/Lucas12346548/Calco/actions/workflows/publier.yml).

Sur un écran réglé à 200 %, l'image de la fenêtre est quatre fois plus grande et prend environ 2 Mo de plus.

## Antivirus

Calco est récent et pas signé. Un antivirus, Windows Defender compris, peut donc le signaler par erreur. Le code est public : tu peux le lire et le compiler toi même.

## Vie privée

1. Tes calculs restent sur ton PC et ne sont jamais enregistrés. Calco garde seulement ton thème et la date de sa dernière recherche de mise à jour.
2. Calco n'envoie aucune statistique.
3. Calco contacte seulement GitHub, pour les mises à jour. La version sans installation ne contacte personne.

## Questions

**Comment ne jamais aller sur Internet ?**
Prends la version `sans-installation.exe`.

**Pourquoi mon résultat contient un E ?**
C'est l'écriture des très grands ou très petits nombres. `1,5E20` veut dire 1,5 × 10 puissance 20.

**J'ai trouvé un bug.**
[Ouvre un ticket](https://github.com/Lucas12346548/Calco/issues) avec ta version de Windows, celle de Calco et le calcul qui pose problème.

## Compiler

Sous Windows, installe [Rust](https://rustup.rs), Visual Studio Build Tools avec "Développement Desktop en C++" et [Inno Setup 6](https://jrsoftware.org/isinfo.php), puis :

```powershell
./compiler.ps1
```

Les fichiers arrivent dans `dist`. Pour le programme seul, `cargo build --release` suffit. Les tests se lancent avec `cargo test --lib`.

## Publier une version

1. Change le numéro dans `Cargo.toml`, puis lance `cargo check` pour mettre à jour `Cargo.lock`.
2. Note les changements dans `CHANGEMENTS.md`, sous `## Version X`.
3. Envoie les changements sur la branche `main`.

GitHub compile, essaie l'installation, la RAM et la mise à jour sur Windows, publie la version, puis l'annonce sur Discord. Si un essai échoue, rien ne sort. Une version déjà publiée n'est pas remplacée.

L'annonce utilise le secret `DISCORD_WEBHOOK` et la variable `DISCORD_ID` du dépôt.

## Dossiers du dépôt

| Dossier | Contenu |
| --- | --- |
| `src` | la calculatrice et son programme de mise à jour |
| `installer` | l'installateur Inno Setup |
| `assets` | l'icône, la police et le manifeste |
| `images` | la bannière, le logo et les captures de cette page |
| `essais` | l'essai complet lancé sur Windows |
| `examples` | les captures et la démo, dessinées par le vrai code de Calco |

## Licence

[MIT](LICENSE) pour le code. La police Rubik est sous [licence SIL OFL](assets/RUBIK-LICENSE.txt).
