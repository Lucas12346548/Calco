# Mesure le processeur et la mémoire d'un Calco, sans rien modifier : ouverture, 60 s au repos, utilisation, 60 s au repos.
# Exemple : ./essais/mesures.ps1 dist/Calco.exe "1.3.0"
param([string]$Exe, [string]$Nom = 'Calco', [int]$Repos = 60, [switch]$SansClavier)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/outils.ps1"
$coeurs = [Environment]::ProcessorCount
function Memoire($quand, $p) {
    $p.Refresh()
    $c = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$($p.Id)"
    '{0} | {1} | RAM Gestionnaire {2:n2} Mo | mémoire privée {3:n2} Mo | total avec DLL partagées {4:n2} Mo | poignées {5} | fils {6}' -f $Nom, $quand, ($c.WorkingSetPrivate/1MB), ($c.PrivateBytes/1MB), ($c.WorkingSet/1MB), $c.HandleCount, $c.ThreadCount | Write-Host
}
function Processeur($quand, $p, $action) {
    $p.Refresh(); $a = $p.TotalProcessorTime.TotalMilliseconds; [uint64]$c1 = 0; [void][Mes]::QueryProcessCycleTime($p.Handle, [ref]$c1)
    $s = [Diagnostics.Stopwatch]::StartNew(); & $action; $s.Stop()
    $p.Refresh(); $b = $p.TotalProcessorTime.TotalMilliseconds; [uint64]$c2 = 0; [void][Mes]::QueryProcessCycleTime($p.Handle, [ref]$c2)
    '{0} | {1} | processeur {2:n0} ms en {3:n1} s = {4:n3} % sur {5} coeurs | {6:n1} millions de cycles' -f $Nom, $quand, ($b-$a), $s.Elapsed.TotalSeconds, (100*($b-$a)/$s.Elapsed.TotalMilliseconds/$coeurs), $coeurs, (($c2-$c1)/1e6) | Write-Host
}
[Mes]::Animations()
[void][Mes]::SetCursorPos(5, 5)
$p = Start-Process $Exe -PassThru; $null = $p.Handle
$h = [IntPtr]::Zero; $s = [Diagnostics.Stopwatch]::StartNew()
while ($s.Elapsed.TotalSeconds -lt 20) { $h = [Mes]::FindWindow('CalcoWindow', [NullString]::Value); if ($h -ne [IntPtr]::Zero -and [Mes]::IsWindowVisible($h)) { break }; Start-Sleep -Milliseconds 5 }
if ($h -eq [IntPtr]::Zero) { throw 'fenêtre introuvable' }
[void][Mes]::SetForegroundWindow($h)
Start-Sleep 6
Memoire 'ouvert depuis 6 s' $p
Processeur "repos $Repos s" $p { Start-Sleep $Repos }
Memoire 'après le repos' $p
if (-not $SansClavier) {
    Processeur 'souris qui balaie les touches, 10 s' $p { [Mes]::Sweep($h, 10) }
    Memoire 'juste après la souris' $p
    [Mes]::Move($h, 60, 340); Start-Sleep 3
    Processeur 'souris immobile sur une touche, 20 s' $p { Start-Sleep 20 }
    Processeur '40 calculs au clavier' $p { foreach ($i in 1..40) { [Mes]::Keys($h, "$i*12`r", 30) } }
    Memoire 'juste après 40 calculs' $p
    [void][Mes]::SetCursorPos(5, 5); Start-Sleep 6
    Memoire '6 s après les calculs' $p
    Processeur "repos $Repos s après usage" $p { Start-Sleep $Repos }
    Memoire 'fin' $p
    [void][Mes]::ShowWindow($h, 6); Start-Sleep 2
    Processeur 'fenêtre réduite, touches envoyées' $p { [Mes]::Keys($h, '12+34=12+34=', 60) }
    Memoire 'fenêtre réduite' $p
}
[void][Mes]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
if (-not $p.WaitForExit(5000)) { $p.Kill(); throw 'ne se ferme pas' }
