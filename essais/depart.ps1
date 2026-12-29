# Départ commun des essais de fonctions et de fenêtre : installe Calco et donne les actions de base. Appelé avec un point.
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
