#!/bin/sh
# Compile Calco et son installateur depuis Linux. Il faut rustup, mingw-w64 et nsis.
set -e
cd "$(dirname "$0")"
CIBLE=x86_64-pc-windows-gnu
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cargo build --release --locked --target $CIBLE $CARGO_EXTRA
mkdir -p dist
cp target/$CIBLE/release/calco.exe dist/Calco.exe
cp target/$CIBLE/release/calco-maj.exe dist/Calco-maj.exe
cp dist/Calco.exe "dist/Calco-$VERSION-sans-installation.exe"
makensis -V2 -DVERSION="$VERSION" installer/calco.nsi
# Fiche lue par la mise à jour automatique.
F="dist/Calco-$VERSION-Installateur.exe"
printf 'version=%s\nsize=%s\nsha256=%s\n' "$VERSION" "$(stat -c %s "$F")" "$(sha256sum "$F" | cut -d' ' -f1)" > dist/calco-update.txt
