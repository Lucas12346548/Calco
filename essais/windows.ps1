# Essai sur un vrai Windows : installation, RAM, mise à jour depuis un serveur local, fichier altéré, désinstallation.
$ErrorActionPreference = 'Stop'
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$setup = (Resolve-Path "dist/Calco-$version-Installateur.exe").Path
$dossier = Join-Path $env:LOCALAPPDATA 'Programs\Calco'
$exe = Join-Path $dossier 'Calco.exe'
$maj = Join-Path $dossier 'Calco-maj.exe'

function Attendre($quoi, $secondes, $test) {
    $fin = (Get-Date).AddSeconds($secondes)
    while (-not (& $test)) {
        if ((Get-Date) -gt $fin) {
            Get-Content "$env:LOCALAPPDATA\Calco\installation.log" -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "JOURNAL $_" }
            Get-Process *Calco* | ForEach-Object { Write-Host "ENCORE OUVERT $($_.Name)" }
            Get-ChildItem $dossier -Recurse -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "RESTE $($_.FullName)" }
            Write-Host "::error::$quoi : trop long"
            throw "$quoi : trop long"
        }
        Start-Sleep -Milliseconds 500
    }
}
function Code($argument) {
    $p = Start-Process $maj -ArgumentList $argument -PassThru
    $null = $p.Handle
    if (-not $p.WaitForExit(60000)) { throw "$argument : pas de réponse" }
    $p.ExitCode
}

# Une ancienne version déjà installée, avec l'ancien installateur : elle doit être remplacée proprement.
$ancien = Join-Path $env:TEMP 'Calco-1.1.0.exe'
Invoke-WebRequest 'https://github.com/Lucas12346548/Calco/releases/download/v1.1.0/Calco-1.1.0-Installateur.exe' -OutFile $ancien
Start-Process $ancien -ArgumentList '/S' -Wait
if (-not (Test-Path (Join-Path $dossier 'Desinstaller.exe'))) { throw "la 1.1.0 ne s'est pas installée" }

# Installation
$p = Start-Process $setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES' -PassThru -Wait
if ($p.ExitCode -ne 0 -or -not (Test-Path $exe) -or -not (Test-Path $maj)) { throw "installation : code $($p.ExitCode)" }
$cles = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
if ((Test-Path "$dossier\Desinstaller.exe") -or (Test-Path "$cles\Calco") -or -not (Test-Path "$cles\Calco_is1")) { throw "l'ancienne version a laissé des restes" }
Write-Host 'Remplacement de la 1.1.0 : bon.'

# RAM : la mémoire privée est le chiffre du Gestionnaire des tâches.
# La recherche de mise à jour est coupée pour ne mesurer que Calco.
New-Item -Force 'HKCU:\Software\Calco' | Out-Null
$heure = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
New-ItemProperty -Force 'HKCU:\Software\Calco' -Name Verification -PropertyType DWord -Value $heure | Out-Null
function Mesure($quand, $id) {
    $c = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$id"
    $prive = [math]::Round($c.WorkingSetPrivate / 1MB, 2)
    $total = [math]::Round($c.WorkingSet / 1MB, 2)
    $alloue = [math]::Round($c.PrivateBytes / 1MB, 2)
    Write-Host "RAM ${quand} : $prive Mo dans le Gestionnaire des tâches, $total Mo avec les fichiers partagés de Windows, $alloue Mo alloués"
    $prive
}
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
if ($max -ge 5) { throw "Calco dépasse 5 Mo : $max" }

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
    if ((Code 'installer') -ne 0) { throw 'installation de la mise à jour refusée' }
    Attendre 'remplacement des fichiers' 60 { (Test-Path $maj) -and (Get-FileHash $maj).Hash -eq $attendu }
    Attendre 'relance de Calco' 30 { $calco.HasExited -and (Get-Process Calco -ErrorAction SilentlyContinue) }

    Copy-Item essai/Calco-maj.exe $maj -Force
    Add-Content -Path $publie -Value 'x' -NoNewline
    if ((Code 'installer') -ne 1) { throw 'un installateur modifié a été accepté' }
    Set-Content $fiche '<html>'
    if ((Code 'verifier') -ne 1) { throw 'une fiche abîmée a été acceptée' }
} finally { Stop-Process -Id $serveur.Id -Force }

# Désinstallation, avec Calco ouvert
Start-Process (Join-Path $dossier 'unins000.exe') -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES' -Wait
Attendre 'désinstallation' 30 { -not (Test-Path $dossier) }
if (Test-Path 'HKCU:\Software\Calco') { throw 'des réglages sont restés' }
Write-Host 'Tous les essais sont bons.'
exit 0
