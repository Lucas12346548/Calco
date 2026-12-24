# L'image à l'écran après des dessins partiels doit être la même qu'après un dessin complet.
param([string]$Exe)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/outils.ps1"
function Image($h) { Photo $h "$env:TEMP/photo.png"; (Get-FileHash "$env:TEMP/photo.png").Hash }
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
[void][Mes]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); $p.WaitForExit(5000) | Out-Null
