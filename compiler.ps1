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
$dedans = $false
foreach ($ligne in Get-Content CHANGEMENTS.md -Encoding utf8) {
    if ($ligne -match '^## ') { $dedans = $ligne.Trim() -eq "## Version $version" }
    # « - **Titre** : explication. » devient « Titre : explication. » : Calco 1.3.0 ne lit pas le gras.
    elseif ($dedans -and $ligne -match '^- \*\*(.+?)\*\* : (.+)$') { $fiche += "note=$($Matches[1]) : $($Matches[2].Trim())`n" }
}
# Calco 1.2.0 refuse une fiche de plus de 4096 octets.
if ([Text.Encoding]::UTF8.GetByteCount($fiche) -gt 4000) { throw 'Les nouveautés sont trop longues pour la fiche.' }
[IO.File]::WriteAllText("$PSScriptRoot/dist/calco-update.txt", $fiche)
Get-ChildItem dist | Format-Table Name, Length
