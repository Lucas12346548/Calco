# Les langues sur un vrai Windows : langue trouvée au premier lancement, choix à la main, retour à Windows,
# mêmes calculs partout, notes de version et installateur.
# -Windows : langue que Calco doit trouver seul sur ce PC.
param([string]$Captures = 'captures', [string]$Windows = 'en', [string]$Decimale = '.')
$ErrorActionPreference = 'Stop'
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$setup = (Resolve-Path "dist/Calco-$version-Installateur.exe").Path
$dossier = Join-Path $env:LOCALAPPDATA 'Programs\Calco'
$exe = Join-Path $dossier 'Calco.exe'
$cle = 'HKCU:\Software\Calco'
. "$PSScriptRoot/outils.ps1"
New-Item -ItemType Directory -Force $Captures | Out-Null
$Captures = (Resolve-Path $Captures).Path
[Mes]::Animations()
$copier = "$([char]3)"; $coller = "$([char]22)"; $echap = "$([char]27)"
$decimales = @{ fr = ','; en = '.'; es = ',' }

function Valeur($nom) { (Get-ItemProperty $cle -ErrorAction SilentlyContinue).$nom }
function Lancer {
    $script:p = Start-Process $exe -PassThru; $null = $p.Handle
    Attendre 'ouverture' 10 { (Fenetre 'CalcoWindow') -ne [IntPtr]::Zero }
    $script:h = Fenetre 'CalcoWindow'
    [void][Mes]::SetForegroundWindow($h); Start-Sleep -Milliseconds 1300
}
function Quitter { [void][Mes]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); if (-not $p.WaitForExit(5000)) { throw 'Calco ne se ferme pas' } }
function Clic($x, $y) { [Mes]::Click($h, $x, $y); Start-Sleep -Milliseconds 120 }
function Touches($t) { [Mes]::Keys($h, $t, 25) }
function Voir($attendu, $quoi) {
    for ($i = 0; $i -lt 8; $i++) { Start-Sleep -Milliseconds 120; try { $vu = Get-Clipboard -Raw } catch { }; if ($vu -eq $attendu) { return } }
    Photo $h "$Captures/echec-langue.png"; throw "$quoi : '$vu' au lieu de '$attendu'"
}
function Calcul($c, $attendu, $quoi) { [Mes]::Key($h, 0x2E); Set-Clipboard 'rien'; Touches "$c`r$copier"; Voir $attendu "$quoi, $c" }
function Image($nom) { [void][Mes]::SetCursorPos(5, 5); Start-Sleep -Milliseconds 500; Photo $h "$Captures/$nom.png" }
function Tenir($quoi, $oui) { if (-not $oui) { Photo $h "$Captures/echec-langue.png"; throw $quoi } }

# L'installateur suit la langue de Windows, ou celle demandée.
if (Test-Path "$dossier\Desinstaller.exe") { Start-Process "$dossier\Desinstaller.exe" '/S' -Wait; Attendre 'désinstallation' 20 { -not (Test-Path $dossier) } }
Remove-Item $cle -Recurse -ErrorAction SilentlyContinue
foreach ($code in @('') + @($langues.Keys)) {
    $l = if ($code) { $code } else { $Windows }
    $p = if ($code) { Start-Process $setup "/LANGUE $code" -PassThru } else { Start-Process $setup -PassThru }
    $null = $p.Handle
    Attendre 'installateur' 10 { (Fenetre 'CalcoInstallateur') -ne [IntPtr]::Zero }
    $h = Fenetre 'CalcoInstallateur'; Start-Sleep -Milliseconds 700
    Tenir "titre de l installateur, $l : $([Mes]::Title($h))" ([Mes]::Title($h) -eq (Texte $l 'installer.title'))
    if ($code) { Image "installateur-$code" }
    Clic 53 469; Start-Sleep -Milliseconds 500
    Tenir "options de l installateur, $l : $([Mes]::Title($h))" ([Mes]::Title($h) -eq (Texte $l 'installer.title_options'))
    [Mes]::Key($h, 27); Start-Sleep -Milliseconds 400
    if ($code) { [Mes]::Key($h, 27) } else {
        [Mes]::Key($h, 13)
        Attendre 'installation' 20 { [Mes]::Title($h) -eq (Texte $l 'installer.done') }
        Image 'installateur-fin'; [Mes]::Key($h, 27)
    }
    if (-not $p.WaitForExit(5000)) { throw 'l installateur ne se ferme pas' }
}
$lien = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'Calco.lnk'))
if ($lien.Description -ne (Texte $Windows 'app.description')) { throw "raccourci : $($lien.Description)" }
Write-Host "Installateur : $Windows trouvé seul, trois langues demandées, bon."

# Premier lancement : Calco prend la langue de Windows sans rien demander.
Lancer
Calcul '1/4' "0$($Decimale)25" 'premier lancement'
Image 'premier-lancement'
Clic 135 23; Start-Sleep -Milliseconds 600; Image 'premier-parametres'

# Chaque langue à la souris : effet immédiat, réglage écrit, gardé après un redémarrage.
$ligne = 0
$calculs = @(@('0,1+0,2', '0,3'), @('1/3', '0,3333333333333333'), @('1234567,5*2', '2469135'), @('5000/3', '1666,666666666667'), @('200+10%', '220'), @('2^0,5', '1,414213562373095'), @('9^99', '2,951266543065275E94'), @('7,25*4-40', '-11'))
foreach ($code in $langues.Keys) {
    Clic 170 326; Start-Sleep -Milliseconds 700
    if ($ligne -eq 0) { Image 'choix-langue' }
    Clic 120 (94 + 24 + 48 * $ligne); Start-Sleep -Milliseconds 300; $ligne++
    Tenir "choix de $code : $(Valeur 'LangueAuto') $(Valeur 'Langue')" ((Valeur 'LangueAuto') -eq 0 -and (Valeur 'Langue') -eq $langues[$code])
    Clic 27 70; Start-Sleep -Milliseconds 600; Image "parametres-$code"
    [Mes]::Key($h, 0x23); Start-Sleep -Milliseconds 600; Image "parametres-bas-$code"
    Touches $echap; Start-Sleep -Milliseconds 400
    foreach ($tour in 'sans relancer', 'après un redémarrage') {
        $d = $decimales[$code]
        if ($tour -ne 'sans relancer') { Quitter; Lancer }
        foreach ($c in $calculs) { Calcul $c[0].Replace(',', $d) $c[1].Replace(',', $d) "$code $tour" }
        # Un nombre copié d'un tableur, avec ses milliers, reste le même nombre.
        $colle = @{ fr = "1$([char]0x202f)234,5"; en = '1,234.5'; es = '1.234,5' }[$code]
        [Mes]::Key($h, 0x2E); Set-Clipboard $colle; Touches $coller; Start-Sleep -Milliseconds 200; Touches "$copier"; Voir "1234$($d)5" "$code, coller $colle"
    }
    [Mes]::Key($h, 0x2E); Touches "1234567$($d)5*2"; Image "calcul-$code"
    [Mes]::Key($h, 0x2E); Touches "5/0`r"; Image "erreur-$code"
    Touches 'h'; Start-Sleep -Milliseconds 400; Image "historique-$code"; Touches $echap
    Clic 135 23; Start-Sleep -Milliseconds 700
}
# En anglais, la virgule des milliers est ignorée au clavier.
Clic 170 326; Start-Sleep -Milliseconds 700; Clic 120 166; Touches "$echap$echap"; Start-Sleep -Milliseconds 400
Calcul '1,234.5+1' '1235.5' 'virgule des milliers'
Clic 135 23; Start-Sleep -Milliseconds 700
Write-Host "Choix à la main : trois langues, $($calculs.Count) calculs avant et après un redémarrage, bon."

# Retour à la langue de Windows.
Clic 170 326; Start-Sleep -Milliseconds 700; Clic 120 $(if ($Windows -eq 'es') { 118 } else { 214 }); Clic 27 70; Start-Sleep -Milliseconds 600
Clic 290 374; Start-Sleep -Milliseconds 300
Tenir 'le retour à la langue de Windows ne marche pas' ((Valeur 'LangueAuto') -eq 1)
Touches $echap; Start-Sleep -Milliseconds 400; Calcul '1/4' "0$($Decimale)25" 'retour à Windows'
Quitter; Lancer; Calcul '1/4' "0$($Decimale)25" 'retour à Windows, relancé'
Quitter
Write-Host 'Retour à la langue de Windows : bon.'

# Notes de version et désinstallation dans chaque langue.
foreach ($code in $langues.Keys) {
    Langue $code; New-ItemProperty -Force $cle -Name NotesVues -PropertyType DWord -Value 1003000 | Out-Null
    Lancer
    $t = (Texte $code 'notes.window_title').Replace('{version}', $version)
    Tenir "notes en $code : $([Mes]::Title($h))" ([Mes]::Title($h) -eq $t)
    Image "notes-$code"; Quitter
    $p = Start-Process "$dossier\Desinstaller.exe" -PassThru
    Attendre 'fenêtre de désinstallation' 10 { (Fenetre 'CalcoInstallateur') -ne [IntPtr]::Zero }
    $h = Fenetre 'CalcoInstallateur'; Start-Sleep -Milliseconds 600
    Tenir "désinstallation en $code : $([Mes]::Title($h))" ([Mes]::Title($h) -eq (Texte $code 'installer.title_uninstall'))
    Image "desinstaller-$code"; [Mes]::Key($h, 27)
    Attendre 'fermeture' 10 { (Fenetre 'CalcoInstallateur') -eq [IntPtr]::Zero }
}
Remove-Item $cle -Recurse -ErrorAction SilentlyContinue
Write-Host 'Langues : tous les essais sont bons.'
exit 0
