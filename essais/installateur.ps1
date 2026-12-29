# Installateur sur un vrai Windows : vitesse, mémoire, écrans, annulation, coupures, désinstallation.
param([string]$Captures = 'captures')
$ErrorActionPreference = 'Stop'
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$setup = (Resolve-Path "dist/Calco-$version-Installateur.exe").Path
$dossier = Join-Path $env:LOCALAPPDATA 'Programs\Calco'
$exe = Join-Path $dossier 'Calco.exe'
$cle = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Calco'
$bureau = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Calco.lnk'
$menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Calco.lnk'
. "$PSScriptRoot/outils.ps1"
New-Item -ItemType Directory -Force $Captures | Out-Null
$Captures = (Resolve-Path $Captures).Path
Write-Host "Écran $([Mes]::Screen(1920, 1080))"
[Mes]::Animations()
[void][Mes]::SetCursorPos(5, 5)
function Ouvrir([string[]]$a = @()) {
    $s = [Diagnostics.Stopwatch]::StartNew()
    $p = if ($a) { Start-Process $script:setup -ArgumentList $a -PassThru } else { Start-Process $script:setup -PassThru }
    $null = $p.Handle
    $ms = [Mes]::Wait('CalcoInstallateur', $s, 10000)
    if ($ms -lt 0) { throw 'la fenêtre ne s ouvre pas' }
    $script:h = Fenetre 'CalcoInstallateur'
    $script:p = $p
    $ms
}
function Lien($f) { (New-Object -ComObject WScript.Shell).CreateShortcut($f).TargetPath }
function Vider { if (Test-Path "$dossier\Desinstaller.exe") { Start-Process "$dossier\Desinstaller.exe" '/S' -Wait; Attendre 'désinstallation' 20 { -not (Test-Path $dossier) } } }
Vider

# Vitesse d'ouverture : dix ouvertures, fermées par Échap.
$temps = foreach ($i in 1..10) { Ouvrir; Start-Sleep -Milliseconds 400; [Mes]::Key($h, 27); if (-not $p.WaitForExit(5000) -or $p.ExitCode -ne 2) { throw 'Échap ne ferme pas' } }
if (Test-Path $dossier) { throw 'une installation annulée a laissé des fichiers' }
$tri = $temps | Sort-Object
Write-Host ("MESURE fenêtre affichée : première {0:n0} ms, milieu {1:n0} ms, pire {2:n0} ms" -f $temps[0], $tri[5], $tri[9])

# Première installation, avec la touche Entrée.
$null = Ouvrir; Start-Sleep 1; Photo $h "$Captures/1-accueil.png"
[Mes]::Click($h, 53, 469); Start-Sleep 1; [void][Mes]::SetCursorPos(5, 5); Start-Sleep 1; Photo $h "$Captures/2-options.png"
if ([Mes]::Title($h) -ne "Options d'installation de Calco") { throw 'le lien Options ne marche pas' }
[Mes]::Key($h, 27); Start-Sleep -Milliseconds 500
$s = [Diagnostics.Stopwatch]::StartNew()
[Mes]::Key($h, 13)
$ms = [Mes]::WaitTitle($h, 'Calco est installé', $s, 20000)
if ($ms -lt 0) { throw "installation : $([Mes]::Title($h))" }
Start-Sleep 1; Photo $h "$Captures/4-fin.png"
$p.Refresh()
Write-Host ("MESURE installation : {0:n0} ms entre la touche Entrée et l'écran de fin" -f $ms)
Write-Host ("MESURE mémoire de l'installateur : pic {0:n1} Mo avec les fichiers de Windows, {1:n1} Mo privés" -f ($p.PeakWorkingSet64 / 1MB), ($p.PrivateMemorySize64 / 1MB))
$c = (Get-Item $exe).Length + (Get-Item "$dossier\Calco-maj.exe").Length
$z = (Get-Item $setup).Length
Write-Host ("MESURE poids : Calco {0:n0} octets, installateur complet {1:n0} octets, programme d'installation seul {2:n0} octets" -f $c, $z, (Get-Item "$dossier\Desinstaller.exe").Length)
if ((Lien $bureau) -ne $exe -or (Lien $menu) -ne $exe) { throw "raccourcis : $(Lien $bureau) $(Lien $menu)" }
$f = Get-ItemProperty $cle
Write-Host "Fiche Windows : $($f.DisplayName) $($f.DisplayVersion), $($f.EstimatedSize) Ko, icône $($f.DisplayIcon), $($f.UninstallString)"
[Mes]::Click($h, 686, 469)
Attendre 'bouton Lancer Calco' 10 { (Fenetre 'CalcoWindow') -ne [IntPtr]::Zero }
if (-not $p.WaitForExit(5000) -or $p.ExitCode -ne 0) { throw 'mauvais code de sortie' }

# Bouton Parcourir : la fenêtre de Windows s'ouvre, s'annule, puis choisit un dossier.
Get-Process Calco -ErrorAction SilentlyContinue | ForEach-Object { [void]$_.CloseMainWindow(); [void]$_.WaitForExit(5000) }
Vider
$choisi = 'C:\Dossier choisi à la main'; New-Item -ItemType Directory -Force $choisi | Out-Null
$titre = "Dossier d$([char]0x2019)installation de Calco"
$null = Ouvrir @('/D', "`"$choisi`""); Start-Sleep -Milliseconds 500
[Mes]::Click($h, 53, 469); Start-Sleep -Milliseconds 500
foreach ($bouton in 2, 1) {
    [Mes]::Click($h, 678, 195)
    Attendre 'fenêtre Parcourir' 15 { [Mes]::FindWindow('#32770', $titre) -ne [IntPtr]::Zero }
    Start-Sleep 2
    [void][Mes]::PostMessage([Mes]::FindWindow('#32770', $titre), 0x111, [IntPtr]$bouton, [IntPtr]::Zero)
    Attendre 'fermeture de Parcourir' 10 { [Mes]::FindWindow('#32770', $titre) -eq [IntPtr]::Zero }
    Start-Sleep -Milliseconds 500
}
Photo $h "$Captures/parcourir.png"
# Retour, puis tout au clavier : Tab va sur la case du bureau, Espace la décoche, Entrée installe.
[Mes]::Key($h, 27); Start-Sleep -Milliseconds 300
[Mes]::Key($h, 9); [Mes]::Key($h, 32); Start-Sleep -Milliseconds 300; [Mes]::Key($h, 13)
Attendre 'installation dans le dossier choisi' 20 { [Mes]::Title($h) -eq 'Calco est installé' }
[Mes]::Key($h, 27); [void]$p.WaitForExit(5000)
if (-not (Test-Path "$choisi\Calco\Calco.exe") -or (Test-Path $bureau) -or -not (Test-Path $menu)) { throw 'dossier choisi ou case du bureau' }
Start-Process "$choisi\Calco\Desinstaller.exe" '/S' -Wait
Attendre 'désinstallation du dossier choisi' 20 { -not (Test-Path "$choisi\Calco") }
Write-Host 'Parcourir, Tab, Espace et Entrée : bons.'
Start-Process $setup '/S' -Wait

# Dix installations silencieuses, chronométrées du lancement à la fin.
Get-Process Calco -ErrorAction SilentlyContinue | ForEach-Object { [void]$_.CloseMainWindow(); [void]$_.WaitForExit(5000) }
$tri = foreach ($i in 1..10) { (Measure-Command { $q = Start-Process $setup '/S' -PassThru -Wait }).TotalMilliseconds; if ($q.ExitCode) { throw 'code' } }
$tri = $tri | Sort-Object
Write-Host ("MESURE installation silencieuse : milieu {0:n0} ms, pire {1:n0} ms" -f $tri[5], $tri[9])

# Annulation pendant l'installation : un fichier de Calco est tenu, l'installateur attend.
$empreinte = (Get-FileHash $exe).Hash
$tenu = [IO.File]::Open($exe, 'Open', 'Read', 'Read')
$null = Ouvrir; Start-Sleep -Milliseconds 500; [Mes]::Key($h, 13); Start-Sleep 1; Photo $h "$Captures/3-installation.png"
[Mes]::Click($h, 686, 469)
if (-not $p.WaitForExit(8000) -or $p.ExitCode -ne 2) { throw 'le bouton Annuler ne marche pas' }
if ((Get-FileHash $exe).Hash -ne $empreinte -or (Get-ChildItem $dossier -Filter '*.nouveau')) { throw 'annulation : restes' }
Write-Host 'Annulation pendant l installation : version en place intacte, aucun reste.'
# Le fichier reste tenu : écran d'erreur, puis Réessayer une fois le fichier rendu.
$null = Ouvrir; Start-Sleep -Milliseconds 500; [Mes]::Key($h, 13)
Attendre 'écran d erreur' 20 { [Mes]::Title($h) -eq "L'installation de Calco a échoué" }
Start-Sleep 1; Photo $h "$Captures/5-erreur.png"
$tenu.Close()
[Mes]::Click($h, 686, 469)
Attendre 'Réessayer' 20 { [Mes]::Title($h) -eq 'Calco est installé' }
[Mes]::Key($h, 27); [void]$p.WaitForExit(5000)
Write-Host 'Erreur puis Réessayer : bon.'

# Disque absent.
$q = Start-Process $setup -ArgumentList '/S', '/D', 'Q:\rien' -PassThru -Wait
if ($q.ExitCode -ne 1) { throw 'un disque absent doit échouer' }

# Coupures : l'installateur est tué à un moment au hasard. Calco doit toujours rester entier.
$neuf = @{}; Get-ChildItem $dossier | ForEach-Object { $neuf[$_.Name] = (Get-FileHash $_).Hash }
$vieux = Join-Path $env:TEMP 'vieux'; New-Item -ItemType Directory -Force $vieux | Out-Null
foreach ($n in $neuf.Keys) { [IO.File]::WriteAllBytes("$vieux\$n", [IO.File]::ReadAllBytes("$dossier\$n") + [byte[]](1..99)) }
$ancien = @{}; Get-ChildItem $vieux | ForEach-Object { $ancien[$_.Name] = (Get-FileHash $_).Hash }
$bilan = @{ avant = 0; apres = 0; melange = 0 }
$alea = [Random]::new(5)
foreach ($i in 1..60) {
    Copy-Item "$vieux\*" $dossier -Force
    $q = Start-Process $setup '/S' -PassThru; $null = $q.Handle
    Start-Sleep -Milliseconds $alea.Next(5, 260)
    if (-not $q.HasExited) { $q.Kill(); $q.WaitForExit() }
    $n = 0
    foreach ($k in $neuf.Keys) {
        $x = (Get-FileHash "$dossier\$k").Hash
        if ($x -eq $neuf[$k]) { $n++ } elseif ($x -ne $ancien[$k]) { throw "coupure $i : $k est abîmé" }
    }
    $bilan[$(if ($n -eq 0) { 'avant' } elseif ($n -eq 3) { 'apres' } else { 'melange' })]++
}
Write-Host "Coupures : 60 essais, aucun fichier abîmé. Ancienne version entière $($bilan.avant) fois, nouvelle entière $($bilan.apres) fois, entre les deux $($bilan.melange) fois."
$q = Start-Process $setup '/S' -PassThru -Wait
if ((Get-FileHash $exe).Hash -ne $neuf['Calco.exe'] -or (Get-ChildItem $dossier -Filter '*.nouveau')) { throw 'la reprise après coupure a échoué' }

# La touche Calculatrice suit Calco, puis part avec lui.
$app = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\AppKey\18'
New-Item -Force $app | Out-Null; New-ItemProperty -Force $app -Name ShellExecute -Value "`"$exe`" /TOUCHE" | Out-Null
# Autre dossier, avec espaces et accents. L'ancien dossier est nettoyé, les raccourcis suivent.
$autre = 'C:\Été à la plage\Mes outils préférés'
$q = Start-Process $setup -ArgumentList '/S', '/D', "`"$autre`"" -PassThru -Wait
if ($q.ExitCode -ne 0 -or -not (Test-Path "$autre\Calco\Calco.exe") -or (Test-Path $dossier)) { throw 'dossier avec accents' }
if ((Lien $bureau) -ne "$autre\Calco\Calco.exe" -or (Get-ItemProperty $cle).InstallLocation -ne "$autre\Calco") { throw 'raccourci ou fiche de l ancien dossier' }
if ((Get-ItemProperty $app).ShellExecute -ne "`"$autre\Calco\Calco.exe`" /TOUCHE") { throw 'la touche Calculatrice ne suit pas' }
Write-Host "Dossier avec espaces et accents : bon, $((Get-ItemProperty $cle).UninstallString)"

# Netteté : la fenêtre à quatre échelles.
foreach ($e in 100, 125, 150, 200) {
    $ms = Ouvrir @('/ECHELLE', "$e"); Start-Sleep 1
    Photo $h "$Captures/echelle-$e.png"
    $r = New-Object Mes+R; [void][Mes]::GetWindowRect($h, [ref]$r)
    $p.Refresh()
    Write-Host ("MESURE échelle $e % : affichée en {2:n0} ms, fenêtre de $($r.r - $r.l) x $($r.b - $r.t), mémoire {0:n1} Mo privés, pic {1:n1} Mo" -f ($p.PrivateMemorySize64 / 1MB), ($p.PeakWorkingSet64 / 1MB), $ms)
    [Mes]::Key($h, 27); [void]$p.WaitForExit(5000)
}

# Désinstallation avec la fenêtre, en effaçant les réglages.
New-Item -Force 'HKCU:\Software\Calco' | Out-Null
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\Calco" | Out-Null; Set-Content "$env:LOCALAPPDATA\Calco\historique.txt" "d2`t1 + 1"
Start-Process "$autre\Calco\Desinstaller.exe"
Attendre 'fenêtre de désinstallation' 10 { (Fenetre 'CalcoInstallateur') -ne [IntPtr]::Zero }
$h = Fenetre 'CalcoInstallateur'; Start-Sleep 1
[Mes]::Click($h, 36, 409); Start-Sleep 1; Photo $h "$Captures/6-desinstaller.png"
[Mes]::Key($h, 13)
Attendre 'désinstallation' 20 { [Mes]::Title($h) -eq 'Calco est désinstallé' }
Start-Sleep 1; Photo $h "$Captures/7-desinstalle.png"; [Mes]::Key($h, 27)
foreach ($x in "$autre\Calco", $cle, 'HKCU:\Software\Calco', $bureau, $menu, $app, "$env:LOCALAPPDATA\Calco") { if (Test-Path $x) { throw "il reste $x" } }
if (-not (Test-Path $autre)) { throw 'un dossier de l utilisateur a été effacé' }
$q = Start-Process $setup '/S' -PassThru -Wait; Vider
if ((Get-ChildItem $env:TEMP -Filter 'Calco-desinstallation-*').Count -gt 1) { throw 'les copies temporaires s accumulent' }
Write-Host 'Installateur : tous les essais sont bons.'
exit 0
