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

# Notes de version : une première installation n'affiche rien, une mise à jour affiche une seule fois.
Remove-Item $cle -Recurse -ErrorAction SilentlyContinue
Lancer
if ([Mes]::Title($h) -ne 'Calco' -or (Valeur 'NotesVues') -ne $numero) { throw "première installation : $([Mes]::Title($h))" }
Quitter
Langue 'fr'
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
$k = 0; foreach ($f in 'r', 'q', '^', 'p', '<') { $touche[$f] = @([int](45 + 62.4 * $k), 225); $k++ }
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
Write-Host "Souris : les 25 touches et $($calculs.Count) calculs, bon."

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

# Historique : reprendre un résultat, puis tout effacer.
[Mes]::Key($h, 0x2E); Touches "6*7`r"; [Mes]::Key($h, 0x2E); Touches "1+1`r"; [Mes]::Key($h, 0x2E); Touches '100+h'
Start-Sleep -Milliseconds 500; Clic 170 339; Start-Sleep -Milliseconds 400; Touches "`r$copier"; Voir '142' 'reprise dans l historique'
Touches 'h'; Start-Sleep -Milliseconds 500; Photo $h "$Captures/historique.png"; Clic 295 222; Start-Sleep -Milliseconds 300; Photo $h "$Captures/historique-vide.png"; Touches $echap
Write-Host 'Historique des calculs : bon.'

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
foreach ($r in @(@('SuivreWindows', 190), @('Animations', 238), @('LangueAuto', 374), @('Auto', 327))) {
    if ($r[0] -eq 'Auto') { [Mes]::Key($h, 0x23); Start-Sleep -Milliseconds 800 }
    $avant = Valeur $r[0]; Clic 290 $r[1]; $apres = Valeur $r[0]; Clic 290 $r[1]
    if ($apres -eq $avant -or (Valeur $r[0]) -ne $avant) { throw "interrupteur $($r[0]) : $avant, $apres" }
}
Langue 'fr'
Clic 170 544; Start-Sleep -Milliseconds 600; [void][Mes]::SetCursorPos(5, 5); Start-Sleep -Milliseconds 300; Photo $h "$Captures/versions.png"
[Mes]::Key($h, 0x23); Start-Sleep -Milliseconds 700; Photo $h "$Captures/versions-fin.png"
Clic 27 70; Start-Sleep -Milliseconds 500; [Mes]::Key($h, 0x23); Start-Sleep -Milliseconds 800; $avant = Valeur 'Auto'; Clic 290 327
if ((Valeur 'Auto') -eq $avant) { throw 'la flèche de l historique des versions ne revient pas aux paramètres' }
Regler 'Auto' 0; Touches $echap
Quitter; Lancer
Write-Host 'Paramètres et historique des mises à jour : bons.'

# Réduire et rouvrir, puis fermer avec la croix.
Clic 277 23; Start-Sleep -Milliseconds 500
if (-not [Mes]::IsIconic($h)) { throw 'le bouton réduire ne marche pas' }
[void][Mes]::ShowWindow($h, 9); Start-Sleep -Milliseconds 500
Clic 313 23; if (-not $p.WaitForExit(5000)) { throw 'la croix ne ferme pas' }

# Stabilité : deux minutes d'actions au hasard, puis Calco doit être vivant, juste et sans fuite.
Lancer; Start-Sleep 2
$g0 = [Mes]::Gdi($p.Handle); $m0 = $p.PrivateMemorySize64; $h0 = $p.HandleCount
$actions = [Mes]::Monkey($h, 120, 7)
Start-Sleep 3
if ($p.HasExited) { throw 'Calco s est arrêté pendant les actions au hasard' }
$p.Refresh(); if (-not $p.Responding) { throw 'Calco ne répond plus' }
Touches "$echap$echap$echap"; Start-Sleep -Milliseconds 800; [Mes]::Key($h, 0x2E)
Touches "12*12`r$copier"; Voir '144' 'après les actions au hasard'
Start-Sleep 3; $p.Refresh()
$cpu = $p.TotalProcessorTime; Start-Sleep 5; $p.Refresh(); $repos = ($p.TotalProcessorTime - $cpu).TotalMilliseconds
Write-Host ("Stabilité : $actions actions en 120 s. Mémoire privée {0:n2} puis {1:n2} Mo, objets graphiques $g0 puis $([Mes]::Gdi($p.Handle)), poignées $h0 puis $($p.HandleCount), processeur au repos $repos ms." -f ($m0 / 1MB), ($p.PrivateMemorySize64 / 1MB))
if ($p.PrivateMemorySize64 - $m0 -gt 1MB -or [Mes]::Gdi($p.Handle) - $g0 -gt 5 -or $repos -gt 0) { throw 'fuite, ou Calco ne dort plus' }
Quitter
foreach ($i in 1..15) { Lancer; Quitter }
Write-Host 'Quinze ouvertures et fermetures : bon.'
Remove-Item $cle -Recurse -ErrorAction SilentlyContinue
Write-Host 'Fonctions : tous les essais sont bons.'
exit 0
