# Compile Calco et son installateur sous Windows. Les fichiers arrivent dans dist.
# Il faut Rust et Visual Studio Build Tools avec le C++.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location $PSScriptRoot
function Numero($fichier) { (Select-String -Path $fichier -Pattern '^version = "(.+)"')[0].Matches[0].Groups[1].Value }
$version = Numero Cargo.toml
if ((Numero installateur/Cargo.toml) -ne $version) { throw 'Mets le même numéro dans Cargo.toml et installateur/Cargo.toml.' }
cargo build --release --locked
cargo build --release --locked --manifest-path installateur/Cargo.toml
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/release/calco.exe dist/Calco.exe
Copy-Item target/release/calco-maj.exe dist/Calco-maj.exe
Copy-Item dist/Calco.exe "dist/Calco-$version-sans-installation.exe"
# Colle Calco compressé à la fin de l'installateur.
cargo run --release --locked --manifest-path installateur/Cargo.toml --example empaqueter -- installateur/target/release/installateur.exe "dist/Calco-$version-Installateur.exe" dist/Calco.exe dist/Calco-maj.exe
# Fiche lue par la mise à jour automatique, avec les nouveautés de CHANGEMENTS.md.
$f = Get-Item "dist/Calco-$version-Installateur.exe"
$sha = (Get-FileHash $f).Hash.ToLower()
$fiche = "version=$version`nsize=$($f.Length)`nsha256=$sha`n"
# « - **Titre** : explication. » devient « Titre : explication. » : Calco 1.3.0 ne lit pas le gras.
function Nouveautes($fichier, $nom) {
    $dedans = $false; $t = ''
    foreach ($ligne in Get-Content $fichier -Encoding utf8) {
        if ($ligne -match '^## ') { $dedans = $ligne.Trim() -eq "## Version $version" }
        elseif ($dedans -and $ligne -match '^- \*\*(.+?)\*\*( ?: .+)$') { $t += "$nom=$($Matches[1])$($Matches[2].TrimEnd())`n" }
    }
    $t
}
$fiche += Nouveautes CHANGEMENTS.md 'note'
# Calco 1.2.0 refuse une fiche de plus de 4096 octets. Une traduction qui ne rentre pas est laissée de côté : Calco montre alors le français.
function Poids($t) { [Text.Encoding]::UTF8.GetByteCount($t) }
if ((Poids $fiche) -gt 4000) { throw 'Les nouveautés sont trop longues pour la fiche.' }
foreach ($f2 in Get-ChildItem langues/notes.*.md) {
    # Pas d'espace avant les deux points en anglais et en espagnol.
    $t = (Nouveautes $f2 "note.$($f2.Name.Split('.')[1])") -replace '(?m)^(note\.\w+=.*?) : ', '$1: '
    if ((Poids ($fiche + $t)) -le 4000) { $fiche += $t } else { Write-Host "$($f2.Name) : trop long pour la fiche de mise à jour." }
}
[IO.File]::WriteAllText("$PSScriptRoot/dist/calco-update.txt", $fiche)
Get-ChildItem dist | Format-Table Name, Length
