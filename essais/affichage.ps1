# L'image à l'écran après des dessins partiels doit être la même qu'après un dessin complet.
param([string]$Exe)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/outils.ps1"
function Image($h) { Photo $h "$env:TEMP/photo.png"; (Get-FileHash "$env:TEMP/photo.png").Hash }
[Mes]::Animations()
$p = Start-Process $Exe -PassThru
Start-Sleep 3
$h = [Mes]::FindWindow('CalcoWindow', [NullString]::Value)
[void][Mes]::SetForegroundWindow($h)
$etapes = [ordered]@{
    'calcul'      = { [Mes]::Keys($h, "12*3.5+7", 40); [Mes]::Sweep($h, 2) }
    'résultat'    = { [Mes]::Keys($h, "`r", 40) }
    'paramètres'  = { [Mes]::Click($h, 135, 23) }
    'thèmes'      = { [Mes]::Click($h, 170, 145) }
    'autre thème' = { [Mes]::Click($h, 250, 360) }
    'fermé'       = { [Mes]::Keys($h, "$([char]27)$([char]27)", 100) }
    'historique'  = { [Mes]::Click($h, 27, 23) }
}
foreach ($e in $etapes.Keys) {
    & $etapes[$e]; [void][Mes]::SetCursorPos(5, 5); Start-Sleep 2
    $partiel = Image $h
    [void][Mes]::ShowWindow($h, 6); Start-Sleep 1; [void][Mes]::ShowWindow($h, 9); Start-Sleep 2
    $complet = Image $h
    if ($partiel -ne $complet) { throw "affichage différent : $e" }
    Write-Host "affichage | $e | dessin partiel et complet identiques | $($partiel.Substring(0, 8))"
}
# Calcul au clavier, copie du résultat, épingle, puis Suivre Windows.
[Mes]::Keys($h, "$([char]27)$([char]27)(12+8)*3.5/7`r$([char]3)", 40); Start-Sleep 1
if ((Get-Clipboard) -ne '10') { throw "calcul : $(Get-Clipboard)" }
[Mes]::Click($h, 99, 23); Start-Sleep 1
if (-not [Mes]::Topmost($h)) { throw 'épingle' }
[Mes]::Click($h, 99, 23); Start-Sleep 1
if ([Mes]::Topmost($h)) { throw 'épingle, retour' }
function Clarte { Photo $h "$env:TEMP/photo.png"; $b = [Drawing.Bitmap]::new("$env:TEMP/photo.png"); $c = $b.GetPixel(170, 60).GetBrightness(); $b.Dispose(); $c }
$cle = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
New-Item -Force $cle -ErrorAction SilentlyContinue | Out-Null
[Mes]::Keys($h, 's', 40); Start-Sleep 1; [Mes]::Click($h, 170, 190); Start-Sleep 1; [Mes]::Keys($h, "$([char]27)", 40)
$vu = foreach ($clair in 0, 1, 0) {
    New-ItemProperty -Force $cle -Name AppsUseLightTheme -PropertyType DWord -Value $clair | Out-Null
    [Mes]::ColorsChanged(); Start-Sleep 2; Clarte
}
if ($vu[0] -gt 0.4 -or $vu[1] -lt 0.6 -or $vu[2] -gt 0.4) { throw "Suivre Windows : $vu" }
Write-Host 'affichage | clavier, copie, épingle et Suivre Windows | bons'
[void][Mes]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); $p.WaitForExit(5000) | Out-Null
