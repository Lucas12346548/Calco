# Chaque fonction de Calco sur un vrai Windows, à la souris et au clavier : notes de version, touches, historique,
# thèmes, paramètres, puis une longue série d'actions au hasard pour la stabilité.
param([string]$Captures = 'captures')
$ErrorActionPreference = 'Stop'
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$numero = 0; $version.Split('.') | ForEach-Object { $numero = $numero * 1000 + [int]$_ }
$setup = (Resolve-Path "dist/Calco-$version-Installateur.exe").Path
$dossier = Join-Path $env:LOCALAPPDATA 'Programs\Calco'
$exe = Join-Path $dossier 'Calco.exe'
$cle = 'HKCU:\Software\Calco'
$quoi = "Calco $version : quoi de neuf"
Add-Type -AssemblyName System.Windows.Forms
. "$PSScriptRoot/outils.ps1"
New-Item -ItemType Directory -Force $Captures | Out-Null
$Captures = (Resolve-Path $Captures).Path
[Mes]::Animations()
$q = Start-Process $setup '/S' -PassThru; $null = $q.Handle
if (-not $q.WaitForExit(30000) -or $q.ExitCode) { throw 'installation' }

function Regler($nom, $valeur) { New-ItemProperty -Force $cle -Name $nom -PropertyType DWord -Value $valeur | Out-Null }
function Valeur($nom) { (Get-ItemProperty $cle -ErrorAction SilentlyContinue).$nom }
function Lancer {
    $script:p = Start-Process $exe -PassThru; $null = $p.Handle
    Attendre 'ouverture' 10 { (Fenetre 'CalcoWindow') -ne [IntPtr]::Zero }
    $script:h = Fenetre 'CalcoWindow'
    [void][Mes]::SetForegroundWindow($h); Start-Sleep -Milliseconds 1300
}
function Quitter { [void][Mes]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); if (-not $p.WaitForExit(5000)) { throw 'Calco ne se ferme pas' } }
function Clic($x, $y) { [Mes]::Click($h, $x, $y); Start-Sleep -Milliseconds 60 }
function Touches($t) { [Mes]::Keys($h, $t, 25) }
function Presse { for ($i = 0; $i -lt 5; $i++) { Start-Sleep -Milliseconds 120; try { return (Get-Clipboard -Raw) } catch { } } }
function Voir($attendu, $quoi) { $vu = Presse; if ($vu -ne $attendu) { Photo $h "$Captures/echec.png"; throw "$quoi : '$vu' au lieu de '$attendu'" } }
$echap = "$([char]27)"

$histo = "$env:LOCALAPPDATA\Calco\historique.txt"
Remove-Item $histo -ErrorAction SilentlyContinue

# Notes de version : une première installation n'affiche rien, une mise à jour affiche une seule fois.
Remove-Item $cle -Recurse -ErrorAction SilentlyContinue
Lancer
if ([Mes]::Title($h) -ne 'Calco' -or (Valeur 'NotesVues') -ne $numero) { throw "première installation : $([Mes]::Title($h))" }
Quitter
$cas = @(
    @{ nom = 'depuis la version précédente, bouton'; avant = { Regler 'NotesVues' 1003000 }; fermer = $null }
    @{ nom = 'depuis la 1.2.0, Échap'; avant = { Regler 'NotesVues' 1002000 }; fermer = $echap }
    @{ nom = 'depuis une version sans cette information, Entrée'; avant = { Remove-ItemProperty $cle NotesVues; Regler 'Theme' 0 }; fermer = "`r" }
)
$n = 0
foreach ($c in $cas) {
    & $c.avant; Regler 'Auto' 0
    Lancer
    if ([Mes]::Title($h) -ne $quoi) { throw "$($c.nom) : pas de fenêtre, $([Mes]::Title($h))" }
    $n++; [void][Mes]::SetCursorPos(5, 5); Start-Sleep -Milliseconds 300; Photo $h "$Captures/notes-$n.png"
    # Rien ne passe derrière. Les flèches font défiler.
    Touches '78+'; [Mes]::Key($h, 0x28); [Mes]::Key($h, 0x24)
    if ([Mes]::Title($h) -ne $quoi) { throw 'une touche a fermé les notes' }
    if ($c.fermer) { Touches $c.fermer } else {
        # Le bouton est en bas de la carte : on le cherche à sa place réelle.
        for ($y = 540; $y -gt 300 -and [Mes]::Title($h) -eq $quoi; $y -= 12) { Clic 170 $y }
    }
    Start-Sleep -Milliseconds 400
    if ([Mes]::Title($h) -ne 'Calco') { throw "$($c.nom) : les notes restent ouvertes" }
    Touches "$([char]3)"; Voir '0' 'une touche est passée derrière les notes'
    Quitter
    foreach ($i in 1..2) { Lancer; if ([Mes]::Title($h) -ne 'Calco') { throw "$($c.nom) : notes montrées deux fois" }; Quitter }
}
# Coupé brutalement pendant l'affichage : les notes ne reviennent pas.
Regler 'NotesVues' 1003000; Lancer; $p.Kill(); [void]$p.WaitForExit(5000)
Lancer; if ([Mes]::Title($h) -ne 'Calco') { throw 'notes montrées deux fois après une coupure' }; Quitter
Regler 'NotesVues' 9000000; Lancer
if ([Mes]::Title($h) -ne 'Calco' -or (Valeur 'NotesVues') -ne 9000000) { throw 'retour à une ancienne version' }
Write-Host 'Notes de version : première installation, trois mises à jour, relances et coupure, bon.'

# Toutes les touches à la souris. Un clic sur l'écran copie le résultat.
$touche = @{}
$noms = @('C', '(', '%', '/'), @('7', '8', '9', '*'), @('4', '5', '6', '-'), @('1', '2', '3', '+'), @('s', '0', ',', '=')
foreach ($l in 0..4) { foreach ($k in 0..3) { $touche[$noms[$l][$k]] = @((50 + 80 * $k), (280 + 64 * $l)) } }
$k = 0; foreach ($f in 'f', 'r', 'q', '^', 'p', '<') { $touche[$f] = @((40 + 52 * $k), 225); $k++ }
$calculs = @(
    @('789+456=', '1245'), @('123*3=', '369'), @('8/4=', '2'), @('9-5=', '4'), @('(2+3(*4=', '20'), @('200+10%=', '220')
    @('r16=', '4'), @('5q=', '25'), @('2^10=', '1024'), @('p=', '3,141592653589793'), @('12<=', '1'), @('5s=', '-5')
    @('0,1+0,2=', '0,3'), @('1/3=*3=', '1'), @('60/7=', '8,571428571428571'), @('99C', '0'), @('7+8', '15')
)
foreach ($c in $calculs) {
    Clic @($touche['C'])[0] @($touche['C'])[1]
    foreach ($t in $c[0].ToCharArray()) { $xy = $touche["$t"]; Clic $xy[0] $xy[1] }
    Set-Clipboard 'rien'; Clic 170 120; Voir $c[1] "à la souris, $($c[0])"
}
Write-Host "Souris : les touches et $($calculs.Count) calculs, bon."

# Tout au clavier, avec Suppr, F9, retour arrière, copier et coller.
$copier = "$([char]3)"; $coller = "$([char]22)"
foreach ($c in @(@('2+3*4', '14'), @('(1+2)*3', '9'), @('10:4', '2,5'), @('r144', '12'), @("125$([char]8)", '12'), @('0.5x4', '2'))) {
    [Mes]::Key($h, 0x2E); Touches "$($c[0])`r$copier"; Voir $c[1] "au clavier, $($c[0])"
}
[Mes]::Key($h, 0x2E); Touches '8'; [Mes]::Key($h, 0x78); Start-Sleep -Milliseconds 100; Touches $copier; Voir '-8' 'F9'
foreach ($c in @(@('1.234,56 €', '1234,56'), @('100 EUR', '100'), @('1,5E21', '1,5E21'), @('-5', '-5'), @('3 x 4', '12'))) {
    [Mes]::Key($h, 0x2E); Set-Clipboard $c[0]; Touches $coller; Start-Sleep -Milliseconds 150; Touches $copier; Voir $c[1] "coller $($c[0])"
}
[Mes]::Key($h, 0x2E); Touches '5/0'; Set-Clipboard 'gardé'; Touches $copier; Voir 'gardé' 'copie d un calcul impossible'
Write-Host 'Clavier, copier et coller : bon.'

# Corriger au milieu du calcul, avec les flèches puis à la souris.
function Fleche($k, $n = 1) { for ($i = 0; $i -lt $n; $i++) { [Mes]::Key($h, $k); Start-Sleep -Milliseconds 30 } }
$gauche = 0x25; $debut = 0x24; $bout = 0x23; $suppr = 0x2E; $annuler = "$([char]26)"; $refaire = "$([char]25)"
Fleche $suppr; Touches '12+34'; Fleche $gauche 2; Touches "5$copier"; Voir '546' 'flèches, 12+534'
Fleche $debut; Touches "9$copier"; Voir '1446' 'touche Début, 912+534'
Fleche $suppr; Touches $copier; Voir '626' 'Suppr au milieu, 92+534'
Fleche $bout; Touches "0`r"; Fleche $gauche; Photo $h "$Captures/corriger.png"; Touches "$([char]8)1$copier"; Voir '5433' 'flèche après égal, 92+5341'
Fleche $suppr 1; Fleche $bout; Fleche $suppr; Touches '7+8'; Start-Sleep -Milliseconds 500; Clic 290 130; Touches "1$copier"; Voir '25' 'clic dans le calcul, 7+18'
# Revenir en arrière.
Fleche $bout; Fleche $suppr; Touches "6*7`r"; Fleche $suppr; Touches "$annuler$copier"; Voir '42' 'Ctrl Z après C'
Touches "$annuler$annuler$copier"; Voir '6' 'deux Ctrl Z, 6*'; Touches "$refaire$copier"; Voir '42' 'Ctrl Y'
Fleche $suppr; Start-Sleep -Milliseconds 500; Photo $h "$Captures/annuler.png"; Clic 284 178; Touches $copier; Voir '42' 'bouton Annuler'
Write-Host 'Corriger au milieu et revenir en arrière : bon.'

# Fonctions scientifiques, à la souris.
Clic 40 225; Start-Sleep -Milliseconds 700; [void][Mes]::SetCursorPos(5, 5); Start-Sleep -Milliseconds 300; Photo $h "$Captures/fonctions.png"
if ((Valeur 'Fonctions') -ne 1) { throw 'les fonctions ne s ouvrent pas' }
$sci = @{}
foreach ($l in 0..4) { foreach ($k in 0..3) { $sci[$noms[$l][$k]] = @((50 + 80 * $k), [int](327 + 53.3 * $l)) } }
$n = 0; foreach ($f in 'sin', 'cos', 'tan', 'ln', 'log', 'n!', 'asin', 'acos', 'atan', 'e', '1/x', 'deg') { $sci[$f] = @((40 + 52 * ($n % 6)), (250 + 32 * [math]::Floor($n / 6))); $n++ }
function Sci($liste, $attendu) { Clic $sci['C'][0] $sci['C'][1]; foreach ($t in $liste.Split(' ')) { Clic $sci[$t][0] $sci[$t][1] }; Touches $copier; Voir $attendu "fonctions, $liste" }
foreach ($c in @(@('sin 3 0', '0,5'), @('cos 6 0', '0,5'), @('tan 4 5', '1'), @('log 1 0 0 0', '3'), @('ln e', '1'), @('5 n!', '120'), @('4 1/x', '0,25'), @('asin 1', '90'), @('acos 0', '90'), @('atan 1', '45'))) { Sci $c[0] $c[1] }
Clic $sci['deg'][0] $sci['deg'][1]; Sci 'acos 0' '1,5707963267949'
Quitter; Lancer
if ((Valeur 'Radians') -ne 1 -or (Valeur 'Fonctions') -ne 1) { throw 'fonctions ou radians non gardés' }
Sci 'asin 1' '1,5707963267949'
Clic $sci['deg'][0] $sci['deg'][1]; Touches 'f'; Start-Sleep -Milliseconds 500
if ((Valeur 'Fonctions') -ne 0 -or (Valeur 'Radians') -ne 0) { throw 'touche F' }
Write-Host 'Fonctions scientifiques : bonnes.'

# Convertir : poids, puis argent avec les vrais taux de la Banque centrale européenne.
Fleche $suppr; Touches 'c10'; Start-Sleep -Milliseconds 500
Clic 60 61; Start-Sleep -Milliseconds 600; Photo $h "$Captures/types.png"; Clic 90 332; Start-Sleep -Milliseconds 500; Touches $copier; Voir '22,0462262' '10 kg en livres'
Clic 308 61; Touches $copier; Voir '4,5359237' '10 livres en kg'
Clic 60 108; Start-Sleep -Milliseconds 600; Photo $h "$Captures/unites.png"; Clic 90 274; Start-Sleep -Milliseconds 500; Touches $copier; Voir '0,00001' '10 mg en kg'
Remove-ItemProperty $cle -Name Taux, TauxLe -ErrorAction SilentlyContinue
Clic 60 61; Start-Sleep -Milliseconds 600; Clic 90 274
$fin = (Get-Date).AddSeconds(30); while (-not (Valeur 'Taux') -and (Get-Date) -lt $fin) { Start-Sleep -Milliseconds 200 }
if (-not (Valeur 'Taux')) {
    Write-Host '::warning::La Banque centrale européenne ne répond pas. Essai avec des taux écrits à la main.'
    New-ItemProperty -Force $cle -Name Taux -PropertyType String -Value '2026-12-28 USD=1.0677 GBP=0.83538' | Out-Null
    Regler 'TauxLe' ([DateTimeOffset]::Now.ToUnixTimeSeconds()); Quitter; Lancer; Touches 'c'
}
Write-Host "Taux : $((Valeur 'Taux').Substring(0, 40))"
$usd = [decimal]::Parse(([regex]'USD=([\d.]+)').Match((Valeur 'Taux')).Groups[1].Value, [cultureinfo]::InvariantCulture)
$euros = [math]::Round(250 * $usd, 2, 'AwayFromZero').ToString('0.##', [cultureinfo]::InvariantCulture).Replace('.', ',')
Touches $echap; Touches "250$copier"; Voir $euros '250 euros en dollars'; Start-Sleep -Milliseconds 1700; Photo $h "$Captures/argent.png"
Quitter; Lancer; Touches 'c'; Touches "250$copier"; Voir $euros '250 euros en dollars, après un redémarrage'
Touches "$echap$echap"; Touches "2+2$copier"; Voir '4' 'retour à la calculatrice'
Write-Host "Convertisseur : bon, 250 euros valent $euros dollars."

# Aide et nom des boutons.
Fleche $suppr; [Mes]::Move($h, 156, 23); Start-Sleep -Milliseconds 1200; Photo $h "$Captures/nom.png"
[Mes]::Key($h, 0x70); Start-Sleep -Milliseconds 700; Photo $h "$Captures/aide.png"; Touches $echap; Start-Sleep -Milliseconds 400

# Touche Calculatrice du clavier.
$app = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\AppKey\18'
Clic 123 23; Start-Sleep -Milliseconds 700; Clic 290 480; Start-Sleep -Milliseconds 400
if ((Get-ItemProperty $app -ErrorAction SilentlyContinue).ShellExecute -ne "`"$exe`" /TOUCHE") { throw 'la touche Calculatrice n est pas réglée' }
if ([Mes]::GetShellWindow() -eq [IntPtr]::Zero) { Start-Process explorer; Start-Sleep 8 }
Quitter; [Mes]::Tap(0xB7)
$fin = (Get-Date).AddSeconds(12); while ((Fenetre 'CalcoWindow') -eq [IntPtr]::Zero -and (Get-Date) -lt $fin) { Start-Sleep -Milliseconds 100 }
if ((Fenetre 'CalcoWindow') -eq [IntPtr]::Zero) { Get-Process | Sort-Object StartTime -Descending -ErrorAction SilentlyContinue | Select-Object -First 6 Name | Out-String | Write-Host; throw 'la touche Calculatrice n ouvre pas Calco' }
Start-Sleep 1; $h = Fenetre 'CalcoWindow'; $p = Get-Process Calco; $null = $p.Handle
[void][Mes]::ShowWindow($h, 6); Start-Sleep -Milliseconds 500; [Mes]::Tap(0xB7); Attendre 'retour de la fenêtre' 10 { -not [Mes]::IsIconic($h) }
Start-Sleep 1; if (@(Get-Process Calco).Count -ne 1) { throw 'la touche ouvre un deuxième Calco' }
Clic 123 23; Start-Sleep -Milliseconds 700; Clic 290 480; Start-Sleep -Milliseconds 400; Touches $echap
if (Test-Path $app) { throw 'la touche Calculatrice n est pas rendue à Windows' }
Write-Host 'Touche Calculatrice : ouvre Calco, le ramène devant, puis revient à Windows.'

# Historique : reprendre un résultat, puis tout effacer.
[Mes]::Key($h, 0x2E); Touches "6*7`r"; [Mes]::Key($h, 0x2E); Touches "1+1`r"; [Mes]::Key($h, 0x2E); Touches '100+h'
Start-Sleep -Milliseconds 500; Clic 170 339; Start-Sleep -Milliseconds 400; Touches "`r$copier"; Voir '142' 'reprise dans l historique'
Touches 'h'; Start-Sleep -Milliseconds 500; Photo $h "$Captures/historique.png"; Clic 295 222; Start-Sleep -Milliseconds 300; Photo $h "$Captures/historique-vide.png"; Touches $echap
if (Test-Path $histo) { throw 'Effacer laisse le fichier de l historique' }
# Il revient après une fermeture, et même après une coupure.
$suppr = 0x2E
[Mes]::Key($h, $suppr); Touches "123*2`r"; Quitter; Lancer
Touches 'h'; Start-Sleep -Milliseconds 500; Clic 170 277; Start-Sleep -Milliseconds 400; Touches $copier; Voir '246' 'historique après une fermeture'
[Mes]::Key($h, $suppr); Touches "5*5`r"; Start-Sleep -Milliseconds 200; $p.Kill(); [void]$p.WaitForExit(5000); Lancer
Touches 'h'; Start-Sleep -Milliseconds 500; Clic 170 277; Start-Sleep -Milliseconds 400; Touches $copier; Voir '25' 'historique après une coupure'
# Deux fenêtres : chacune garde ses calculs, et la deuxième ne cache pas la première.
$p1 = $p; $h1 = $h; $c1 = Cadre $h1
$p = Start-Process $exe -PassThru; $null = $p.Handle; Attendre 'deuxième fenêtre' 10 { $p.Refresh(); $p.MainWindowHandle -ne [IntPtr]::Zero -and $p.MainWindowHandle -ne $h1 }
$h = $p.MainWindowHandle; Start-Sleep 1
if ((Cadre $h) -eq $c1) { throw 'les deux fenêtres se cachent' }
Touches "3*3`r"; [Mes]::Keys($h1, "4*4`r", 25); Start-Sleep -Milliseconds 300; Quitter; $p = $p1; $h = $h1; Quitter
$l = Get-Content $histo -Encoding utf8; if ($l.Count -ne 4 -or $l[0] -notmatch '^d16' -or $l[1] -notmatch '^d9') { throw "deux fenêtres : $($l -join ' / ')" }
# 60 calculs : les 50 derniers restent. Un fichier abîmé n'empêche pas l'ouverture.
Lancer; foreach ($i in 1..60) { [Mes]::Keys($h, "$i+1`r", 6) }; Start-Sleep -Milliseconds 500; Quitter
$l = Get-Content $histo -Encoding utf8; if ($l.Count -ne 50 -or $l[0] -notmatch '^d61') { throw "60 calculs : $($l.Count) lignes, $($l[0])" }
Set-Content $histo "abîmé`n`td`nd1,1`tx`n$('z' * 90000)"; Lancer; [Mes]::Key($h, $suppr); Touches "2*4`r$copier"; Voir '8' 'historique abîmé'
# Interrupteur coupé : plus rien sur le disque.
Clic 135 23; Start-Sleep -Milliseconds 600; Clic 290 432; Start-Sleep -Milliseconds 300; Touches $echap
if ((Valeur 'Garder') -ne 0 -or (Test-Path $histo)) { throw 'l historique reste malgré l interrupteur' }
[Mes]::Key($h, $suppr); Touches "2*5`r"; Quitter; if (Test-Path $histo) { throw 'historique écrit malgré l interrupteur' }
Regler 'Garder' 1; Lancer
Write-Host 'Historique : reprise, fermeture, coupure, deux fenêtres, 60 calculs, fichier abîmé, interrupteur, bon.'

# Calcul d'heures.
Touches 'c'; Start-Sleep -Milliseconds 400; Clic 60 61; Start-Sleep -Milliseconds 600; Clic 250 506; Start-Sleep -Milliseconds 500; Photo $h "$Captures/heures-vide.png"
Touches "2h45+1h30$copier"; Voir '4h15' 'heures au clavier'; Start-Sleep -Milliseconds 1700; Photo $h "$Captures/heures.png"
Touches "`r"; Start-Sleep -Milliseconds 300; [Mes]::Key($h, $suppr)
Clic $touche['1'][0] $touche['1'][1]; Clic $touche[','][0] $touche[','][1]; Clic $touche['3'][0] $touche['3'][1]; Clic $touche['0'][0] $touche['0'][1]; Touches "*3$copier"; Voir '4h30' 'heures à la souris, 1h30 × 3'
foreach ($c in @(@('2:45 + 1:30', '4h15'), @('45 min + 30 min', '1h15'), @('17h30-9h', '8h30'))) { [Mes]::Key($h, $suppr); Set-Clipboard $c[0]; Touches "$([char]22)$copier"; Voir $c[1] "coller $($c[0])" }
foreach ($u in @(@(250, '8,5'), @(90, '510'))) { Clic 60 167; Start-Sleep -Milliseconds 600; Clic $u[0] $(if ($u[0] -eq 250) { 274 } else { 332 }); Start-Sleep -Milliseconds 500; Touches $copier; Voir $u[1] 'heures dans une autre unité' }
Quitter; Lancer; Touches 'c'; Touches "1h$copier"; Voir '60' 'heures après un redémarrage'
Clic 60 167; Start-Sleep -Milliseconds 600; Clic 90 274; Start-Sleep -Milliseconds 500; Touches "$echap$echap"; Touches "1,5+1$copier"; Voir '2,5' 'la virgule revient dans la calculatrice'
Touches 'h'; Start-Sleep -Milliseconds 500; Photo $h "$Captures/heures-historique.png"; Touches $echap; [Mes]::Key($h, $suppr)
Write-Host 'Calcul d heures : bon.'

# Place et taille de la fenêtre.
[Mes]::Drag($h, 220, 22, -150, -40); $a = Cadre $h
Quitter; Lancer; if ((Cadre $h) -ne $a) { throw "place : $(Cadre $h) au lieu de $a" }
Regler 'X' 90000; Regler 'Y' 90000; $p.Kill(); [void]$p.WaitForExit(5000); Lancer
$z = [Windows.Forms.Screen]::PrimaryScreen.WorkingArea; $r = (Cadre $h).Split(' ') | ForEach-Object { [int]$_ }
if ($r[0] -lt $z.Left -or $r[1] -lt $z.Top -or $r[0] + 340 -gt $z.Right -or $r[1] + 580 -gt $z.Bottom) { throw "écran disparu : fenêtre à $r" }
function Taille { [int](Cadre $h).Split(' ')[2] }
function Proportions($quoi) { $r = (Cadre $h).Split(' ') | ForEach-Object { [int]$_ }; if ([math]::Abs($r[3] - $r[2] * 580 / 340) -gt 1.5) { throw "$quoi : $r" }; if ([math]::Abs((Valeur 'Taille') - $r[2] / 3.4) -gt 1) { throw "$quoi : taille gardée $(Valeur 'Taille') pour $r" } }
Regler 'X' 60; Regler 'Y' 20; $p.Kill(); [void]$p.WaitForExit(5000); Lancer
[Mes]::Drag($h, 337, 577, 60, 60); $w = Taille; if ($w -lt 370) { throw "tirer le coin : $(Cadre $h)" }; Proportions 'coin'; Photo $h "$Captures/taille-grande.png"
[Mes]::Drag($h, 1, 300, 50, 0); if ((Taille) -ge $w) { throw 'tirer la gauche' }; Proportions 'bord gauche'
$w = Taille; $r = (Cadre $h).Split(' ') | ForEach-Object { [int]$_ }; [Mes]::Drag($h, 150, $r[3] - 2, 0, 40); if ((Taille) -le $w) { throw 'tirer le bas' }; Proportions 'bord bas'
$a = Cadre $h; Quitter; Lancer; if ((Cadre $h) -ne $a) { throw "taille : $(Cadre $h) au lieu de $a" }
# Une touche répond à sa nouvelle place.
$k = [Mes]::Zoom($h); [Mes]::Key($h, $suppr); Touches '9'; Clic ($touche['7'][0] * $k) ($touche['7'][1] * $k); Touches $copier; Voir '97' 'touche 7 dans une fenêtre agrandie'
[Mes]::Drag($h, (Taille) - 3, 580 * $k - 3, -400, -400); if ((Taille) -ne 238) { throw "plus petite taille : $(Cadre $h)" }; Proportions 'petite'; Start-Sleep -Milliseconds 400; Photo $h "$Captures/taille-petite.png"
[Mes]::Ctrl(0x30); if ((Taille) -ne 340) { throw "Ctrl 0 : $(Cadre $h)" }
Touches $copier; Voir '97' 'Ctrl 0 n écrit rien'
[void][Mes]::PostMessage($h, 0x20A, [IntPtr]((120 -shl 16) + 8), [IntPtr]::Zero); Start-Sleep -Milliseconds 300; if ((Taille) -ne 374) { throw "Ctrl et molette : $(Cadre $h)" }
[Mes]::Ctrl(0x6D); if ((Taille) -ne 340) { throw "Ctrl moins : $(Cadre $h)" }
[void][Mes]::MoveWindow($h, 300, 80, 340, 580, $true); Start-Sleep -Milliseconds 300
Clic 135 23; Start-Sleep -Milliseconds 600; Clic 300 348; Start-Sleep -Milliseconds 500; if ((Taille) -ne 374) { throw "bouton plus : $(Cadre $h)" }
[Mes]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 40; [Mes]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 500
if ((Taille) -ne 408) { throw "deux clics au même endroit sur plus : $(Cadre $h)" }; Photo $h "$Captures/taille-reglage.png"
foreach ($i in 1..30) { [Mes]::Ctrl(0x6B) }; $r = (Cadre $h).Split(' ') | ForEach-Object { [int]$_ }; if ($r[3] -gt $z.Height -or $r[1] -lt $z.Top -or $r[1] + $r[3] -gt $z.Bottom) { throw "plus grande taille : $r dans $z" }; Proportions 'grande'
Start-Sleep 1; Write-Host "RAM à la plus grande taille, $(Valeur 'Taille') %, au repos : $(Ram $p.Id) Mo."
[Mes]::Ctrl(0x30); Touches $echap; Start-Sleep -Milliseconds 400; if ((Taille) -ne 340) { throw 'retour à la taille de base' }
Write-Host 'Place et taille : bord, coin, molette, clavier, boutons et bornes, bon.'

# Les 18 thèmes, un par un.
Touches 't'; Start-Sleep -Milliseconds 500
foreach ($i in 0..17) {
    [Mes]::Key($h, 0x24); Start-Sleep -Milliseconds 300
    $rang = [math]::Floor($i / 2); $cran = [math]::Max(0, [math]::Ceiling(($rang * 80 - 160) / 72))
    foreach ($j in 1..$cran) { if ($cran) { [Mes]::Key($h, 0x28) } }
    Start-Sleep -Milliseconds 400
    Clic (90 + 160 * ($i % 2)) (246 + 62 + $rang * 80 + 20 - [math]::Min(456, 72 * $cran))
    if ((Valeur 'Theme') -ne $i) { throw "thème $i : $(Valeur 'Theme')" }
}
Touches $echap; Start-Sleep -Milliseconds 400
Write-Host 'Les 18 thèmes : bons.'

# Paramètres : chaque interrupteur est gardé, l'historique des versions s'ouvre et revient.
Clic 135 23; Start-Sleep -Milliseconds 500; Photo $h "$Captures/parametres.png"
foreach ($r in @(@('SuivreWindows', 252), @('Animations', 300), @('Garder', 432), @('Auto', 327))) {
    if ($r[0] -eq 'Auto') { [Mes]::Key($h, 0x23); Start-Sleep -Milliseconds 800 }
    $avant = Valeur $r[0]; Clic 290 $r[1]; $apres = Valeur $r[0]; Clic 290 $r[1]
    if ($apres -eq $avant -or (Valeur $r[0]) -ne $avant) { throw "interrupteur $($r[0]) : $avant, $apres" }
}
Clic 170 544; Start-Sleep -Milliseconds 600; [void][Mes]::SetCursorPos(5, 5); Start-Sleep -Milliseconds 300; Photo $h "$Captures/versions.png"
[Mes]::Key($h, 0x23); Start-Sleep -Milliseconds 700; Photo $h "$Captures/versions-fin.png"
Clic 27 70; Start-Sleep -Milliseconds 500; [Mes]::Key($h, 0x23); Start-Sleep -Milliseconds 800; $avant = Valeur 'Auto'; Clic 290 327
if ((Valeur 'Auto') -eq $avant) { throw 'la flèche de l historique des versions ne revient pas aux paramètres' }
Regler 'Auto' 0; Regler 'Taille' 100; Touches $echap
Quitter; Lancer
Write-Host 'Paramètres et historique des mises à jour : bons.'

# Réduire et rouvrir, puis fermer avec la croix.
Clic 277 23; Start-Sleep -Milliseconds 500
if (-not [Mes]::IsIconic($h)) { throw 'le bouton réduire ne marche pas' }
[void][Mes]::ShowWindow($h, 9); Start-Sleep -Milliseconds 500
Clic 313 23; if (-not $p.WaitForExit(5000)) { throw 'la croix ne ferme pas' }

# Mémoire pendant les animations : Calco garde une image de sa fenêtre le temps du mouvement.
Lancer; Start-Sleep 1; $pic = 0
foreach ($i in 1..12) { foreach ($t in 't', 'c', 'f', 'h', $echap, '7', '+') { Touches $t }; $pic = [math]::Max($pic, (Ram $p.Id)) }
Touches "$echap$echap$echap"; Start-Sleep 2
Write-Host "RAM pendant les animations : $pic Mo, puis $(Ram $p.Id) Mo au repos."
Quitter

# Stabilité : deux minutes d'actions au hasard, puis Calco doit être vivant, juste et sans fuite.
Lancer; Start-Sleep 2
$g0 = [Mes]::Gdi($p.Handle); $m0 = $p.PrivateMemorySize64; $h0 = $p.HandleCount
$actions = [Mes]::Monkey($h, 120, 7)
Start-Sleep 3
if ($p.HasExited) { throw 'Calco s est arrêté pendant les actions au hasard' }
$p.Refresh(); if (-not $p.Responding) { throw 'Calco ne répond plus' }
Touches "$echap$echap$echap$echap$echap$echap"; Start-Sleep -Milliseconds 800; [Mes]::Key($h, 0x2E)
Touches "12*12`r$copier"; Voir '144' 'après les actions au hasard'
Start-Sleep 3; $p.Refresh(); $ram = Ram $p.Id
$cpu = $p.TotalProcessorTime; Start-Sleep 5; $p.Refresh(); $repos = ($p.TotalProcessorTime - $cpu).TotalMilliseconds
Write-Host ("Stabilité : $actions actions en 120 s. Mémoire privée {0:n2} puis {1:n2} Mo, objets graphiques $g0 puis $([Mes]::Gdi($p.Handle)), poignées $h0 puis $($p.HandleCount), processeur au repos $repos ms, RAM $ram Mo." -f ($m0 / 1MB), ($p.PrivateMemorySize64 / 1MB))
if ($p.PrivateMemorySize64 - $m0 -gt 1MB -or [Mes]::Gdi($p.Handle) - $g0 -gt 5 -or $repos -gt 0) { throw 'fuite, ou Calco ne dort plus' }
Quitter
foreach ($i in 1..15) { Lancer; Quitter }
Write-Host 'Quinze ouvertures et fermetures : bon.'
Remove-Item $cle -Recurse -ErrorAction SilentlyContinue
Write-Host 'Fonctions : tous les essais sont bons.'
exit 0
