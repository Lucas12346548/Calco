# Essai sur un vrai Windows : installation, RAM, mise à jour depuis un serveur local, fichier altéré, désinstallation.
$ErrorActionPreference = 'Stop'
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$setup = (Resolve-Path "dist/Calco-$version-Installateur.exe").Path
$dossier = Join-Path $env:LOCALAPPDATA 'Programs\Calco'
$exe = Join-Path $dossier 'Calco.exe'
$maj = Join-Path $dossier 'Calco-maj.exe'

. "$PSScriptRoot/outils.ps1"
function Code($argument) {
    $p = Start-Process $maj -ArgumentList $argument -PassThru
    $null = $p.Handle
    if (-not $p.WaitForExit(60000)) { throw "$argument : pas de réponse" }
    $p.ExitCode
}

# Les anciennes versions déjà installées doivent être remplacées proprement, Calco ouvert, avec les mots que leur mise à jour envoie.
$cles = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$bureau = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Calco.lnk'
$menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Calco.lnk'
foreach ($v in @(@('1.1.0', '/S', '/S /RELANCER'), @('1.2.0', '/VERYSILENT', '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /RELANCER /LOG=x'), @('1.3.0', '/S', '/S /RELANCER'), @("1.4.0", "/S", "/S /RELANCER"), @("1.5.0", "/S", "/S /RELANCER"), @("1.6.0", "/S", "/S /RELANCER"))) {
    $ancien = Join-Path $env:TEMP "Calco-$($v[0]).exe"
    Invoke-WebRequest "https://github.com/Lucas12346548/Calco/releases/download/v$($v[0])/Calco-$($v[0])-Installateur.exe" -OutFile $ancien
    Start-Process $ancien -ArgumentList $v[1] -Wait
    if (-not (Test-Path $exe)) { throw "la $($v[0]) ne s'est pas installée" }
    New-Item -Force 'HKCU:\Software\Calco' | Out-Null
    New-ItemProperty -Force 'HKCU:\Software\Calco' -Name Theme -PropertyType DWord -Value 5 | Out-Null
    $vieux = Start-Process $exe -PassThru
    Start-Sleep 2
    # Sans -Wait : il attendrait aussi le Calco rouvert.
    $p = Start-Process $setup -ArgumentList $v[2] -PassThru; $null = $p.Handle
    if (-not $p.WaitForExit(30000)) { throw 'l installateur ne finit pas' }
    if ($p.ExitCode -ne 0 -or (Get-Item $exe).VersionInfo.ProductVersion -ne $version) { throw "mise à jour depuis la $($v[0]) : code $($p.ExitCode)" }
    if (-not $vieux.HasExited) { throw 'l ancien Calco est resté ouvert' }
    Attendre 'réouverture' 10 { (Fenetre 'CalcoWindow') -ne [IntPtr]::Zero }
    Attendre 'notes de version après la mise à jour' 5 { [Mes]::Title((Fenetre 'CalcoWindow')) -eq "Calco $version : quoi de neuf" }
    Get-Process Calco | ForEach-Object { [void]$_.CloseMainWindow(); [void]$_.WaitForExit(5000) }
    if ((Get-ItemProperty 'HKCU:\Software\Calco').Theme -ne 5) { throw 'le thème est perdu' }
    $f = Get-ItemProperty "$cles\Calco"
    if ($f.DisplayVersion -ne $version -or $f.EstimatedSize -lt 500 -or -not $f.DisplayIcon -or (Test-Path "$cles\Calco_is1")) { throw 'fiche Windows fausse' }
    $noms = (Get-ChildItem $dossier | Sort-Object Name).Name -join ' '
    if ($noms -ne 'Calco-maj.exe Calco.exe Desinstaller.exe') { throw "restes : $noms" }
    if (-not (Test-Path $menu)) { throw 'raccourci du menu Démarrer perdu' }
    Write-Host "Mise à jour depuis la $($v[0]), Calco ouvert : bonne. Fichiers : $noms"
}

# RAM : la mémoire privée est le chiffre du Gestionnaire des tâches.
# La recherche de mise à jour est coupée pour ne mesurer que Calco.
New-Item -Force 'HKCU:\Software\Calco' | Out-Null
function Mesure($quand, $id) {
    $c = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$id"
    $prive = [math]::Round($c.WorkingSetPrivate / 1MB, 2)
    $total = [math]::Round($c.WorkingSet / 1MB, 2)
    $alloue = [math]::Round($c.PrivateBytes / 1MB, 2)
    Write-Host "RAM ${quand} : $prive Mo dans le Gestionnaire des tâches, $total Mo avec les fichiers partagés de Windows, $alloue Mo alloués"
    $prive
}
New-ItemProperty -Force 'HKCU:\Software\Calco' -Name Auto -PropertyType DWord -Value 0 | Out-Null
# Port du serveur d'essai, lu seulement par la version d'essai de Calco-maj.exe.
$env:CALCO_ESSAI_PORT = '8765'
Remove-Item "$env:LOCALAPPDATA\Calco\historique.txt" -ErrorAction SilentlyContinue
$calco = Start-Process $exe -PassThru
Start-Sleep 1
$max = Mesure 'à l''ouverture' $calco.Id
Add-Type -AssemblyName System.Windows.Forms
$null = (New-Object -ComObject WScript.Shell).AppActivate($calco.Id)
foreach ($i in 1..40) { [System.Windows.Forms.SendKeys]::SendWait("$i*12{ENTER}") }
$max = [math]::Max($max, (Mesure 'après 40 calculs' $calco.Id))
Start-Sleep 5
$max = [math]::Max($max, (Mesure 'au repos' $calco.Id))
$avant = (Get-Process -Id $calco.Id).TotalProcessorTime.TotalMilliseconds
Start-Sleep 5
$apres = (Get-Process -Id $calco.Id).TotalProcessorTime.TotalMilliseconds
Write-Host "Processeur au repos : $($apres - $avant) ms en 5 secondes"
# Chaque écran de Calco reste sous 2 Mo.
$h = Fenetre 'CalcoWindow'
foreach ($e in @(@('fonctions', 'f'), @('convertisseur', 'c'), @('thèmes', 't'), @('historique', 'h'), @('paramètres', 's'))) {
    [Mes]::Keys($h, $e[1], 20); Start-Sleep 1; $max = [math]::Max($max, (Mesure "avec $($e[0])" $calco.Id)); if ($e[1] -notin 'f', 'c') { [Mes]::Keys($h, "$([char]27)", 20) }
}
[Mes]::Key($h, 0x70); Start-Sleep 1; $max = [math]::Max($max, (Mesure 'avec l''aide' $calco.Id))
[Mes]::Keys($h, "$([char]27)fc", 60); Start-Sleep 1
if ($max -ge 2) { throw "Calco dépasse 2 Mo : $max" }

# Le vrai programme lit la vraie fiche sur GitHub. Il est toujours au moins aussi récent.
if ((Code 'verifier') -ne 0) { throw 'la recherche sur GitHub ne répond pas' }
Write-Host 'Recherche sur GitHub : bonne.'

# Mise à jour : une version 9.0.0 sur un serveur local, avec Calco ouvert.
$releases = Join-Path $PWD 'site/Lucas12346548/Calco/releases'
New-Item -ItemType Directory -Force "$releases/latest/download", "$releases/download/v9.0.0" | Out-Null
$publie = "$releases/download/v9.0.0/Calco-9.0.0-Installateur.exe"
$fiche = "$releases/latest/download/calco-update.txt"
Copy-Item $setup $publie
(Get-Content -Raw dist/calco-update.txt).Replace("version=$version", 'version=9.0.0') | Set-Content -NoNewline $fiche
$env:CALCO_ESSAI_PORT = '8765'
$serveur = Start-Process python -ArgumentList '-m', 'http.server', '8765', '--bind', '127.0.0.1', '--directory', (Resolve-Path 'site').Path -PassThru -WindowStyle Hidden
try {
    Start-Sleep 3
    $attendu = (Get-FileHash $maj).Hash
    Copy-Item essai/Calco-maj.exe $maj -Force
    if ((Code 'verifier') -ne 9000000) { throw 'version 9.0.0 non trouvée' }
    # Par les paramètres de Calco : vérifier, lire les nouveautés, installer.
    $h = Fenetre 'CalcoWindow'
    [void][Mes]::SetForegroundWindow($h)
    [Mes]::Click($h, 135, 23); Start-Sleep 1
    [Mes]::Key($h, 0x23); Start-Sleep 1
    [Mes]::Click($h, 170, 463); Start-Sleep 3
    Photo $h (Join-Path $PWD 'maj-trouvee.png')
    if ((Get-ItemProperty 'HKCU:\Software\Calco').Disponible -ne 9000000) { throw 'le bouton Vérifier maintenant ne marche pas' }
    [Mes]::Click($h, 207, 23)
    Attendre 'remplacement des fichiers' 60 { (Test-Path $maj) -and (Get-FileHash $maj).Hash -eq $attendu }
    Attendre 'relance de Calco' 30 { $calco.HasExited -and (Get-Process Calco -ErrorAction SilentlyContinue) }

    Copy-Item essai/Calco-maj.exe $maj -Force
    Add-Content -Path $publie -Value 'x' -NoNewline
    if ((Code 'installer') -ne 1) { throw 'un installateur modifié a été accepté' }
    Set-Content $fiche '<html>'
    if ((Code 'verifier') -ne 1) { throw 'une fiche abîmée a été acceptée' }
    # Taux de change : bons, abîmés, absents.
    $banque = Join-Path $PWD 'site/stats/eurofxref'; New-Item -ItemType Directory -Force $banque | Out-Null
    Set-Content "$banque/eurofxref-daily.xml" "<Cube><Cube time='2026-12-28'><Cube currency='USD' rate='1.0677'/></Cube></Cube>"
    if ((Code 'taux') -ne 0) { throw 'taux refusés' }
    Set-Content "$banque/eurofxref-daily.xml" '<html>'
    if ((Code 'taux') -ne 1) { throw 'des taux abîmés ont été acceptés' }
    $env:CALCO_ESSAI_PORT = '9'
    if ((Code 'taux') -ne 2) { throw 'taux : l absence de connexion n est pas reconnue' }
    if ((Code 'verifier') -ne 2) { throw 'l absence de connexion n est pas reconnue' }
    $env:CALCO_ESSAI_PORT = '8765'
    # L'historique revient après la mise à jour : Calco le redonne quand on lui demande de se fermer.
    $h = Fenetre 'CalcoWindow'
    [void][Mes]::PostMessage($h, 0x8001, [IntPtr]::Zero, [IntPtr]::Zero)
    $hist = "$env:LOCALAPPDATA\Calco\historique.txt"
    Attendre 'sauvegarde de l''historique' 10 { Test-Path $hist }
    if ((Get-Content $hist).Count -ne 40) { throw "historique : $((Get-Content $hist).Count) lignes au lieu de 40" }
    Write-Host 'Historique gardé pendant la mise à jour : 40 calculs sur 40.'
    $null = Start-Process $exe
    Attendre 'réouverture' 10 { (Fenetre 'CalcoWindow') -ne [IntPtr]::Zero }
} finally { Stop-Process -Id $serveur.Id -Force }

# Désinstallation, avec Calco ouvert
Start-Process (Join-Path $dossier 'Desinstaller.exe') -ArgumentList '/S' -Wait
Attendre 'désinstallation' 30 { -not (Test-Path $dossier) -and -not (Test-Path "$cles\Calco") }
if (-not (Test-Path 'HKCU:\Software\Calco')) { throw 'les réglages devaient rester' }
if ((Test-Path $bureau) -or (Test-Path $menu)) { throw 'des raccourcis sont restés' }
# Sans « Effacer mes réglages », l'historique reste avec eux. Rien d'autre.
$noms = (Get-ChildItem "$env:LOCALAPPDATA\Calco" -ErrorAction SilentlyContinue).Name -join ' '
if ($noms -ne 'historique.txt') { throw "dossier de Calco après la désinstallation : $noms" }
Remove-Item "$env:LOCALAPPDATA\Calco" -Recurse
Write-Host 'Tous les essais sont bons.'
exit 0
