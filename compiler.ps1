# Compile Calco et son installateur sous Windows. Les fichiers arrivent dans dist.
# Il faut Rust, Visual Studio Build Tools avec le C++, et Inno Setup 6.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location $PSScriptRoot
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
cargo build --release --locked
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/release/calco.exe dist/Calco.exe
Copy-Item target/release/calco-maj.exe dist/Calco-maj.exe
Copy-Item dist/Calco.exe "dist/Calco-$version-sans-installation.exe"
$iscc = @(
    (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 est introuvable.' }
& $iscc /Q "/DVersion=$version" installer/calco.iss
# Fiche lue par la mise à jour automatique.
$f = Get-Item "dist/Calco-$version-Installateur.exe"
$sha = (Get-FileHash $f).Hash.ToLower()
[IO.File]::WriteAllText("$PSScriptRoot/dist/calco-update.txt", "version=$version`nsize=$($f.Length)`nsha256=$sha`n")
Get-ChildItem dist | Format-Table Name, Length
